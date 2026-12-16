#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use onecord_core::config_store::dist_dir;
use onecord_core::discovery::{is_distribution_phoenix, is_onecord_shim};
use std::path::{Path, PathBuf};

#[used]
#[no_mangle]
static ONECORD_SHIM_MARKER: [u8; 24] = *b"ONECORD_LAUNCHER_SHIM_V1";

fn quote_windows_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.chars().any(|c| c == ' ' || c == '\t' || c == '"' || c == '\n' || c == '\r') {
        return arg.to_string();
    }
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        match ch {
            '\\' => backslashes += 1,
            '"' => {
                for _ in 0..(backslashes * 2 + 1) {
                    out.push('\\');
                }
                out.push('"');
                backslashes = 0;
            }
            _ => {
                for _ in 0..backslashes {
                    out.push('\\');
                }
                out.push(ch);
                backslashes = 0;
            }
        }
    }
    for _ in 0..(backslashes * 2) {
        out.push('\\');
    }
    out.push('"');
    out
}

fn resolve_target_and_args() -> Option<(PathBuf, Vec<String>, bool)> {
    let current_exe = std::env::current_exe().ok()?;
    let sibling_original = current_exe.with_file_name("_Discord.exe");
    if sibling_original.is_file() {
        let forwarded: Vec<String> = std::env::args().skip(1).collect();
        return Some((sibling_original, forwarded, false));
    }

    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 {
        let target = PathBuf::from(&args[1]);
        let forwarded: Vec<String> = args[2..].to_vec();
        return Some((target, forwarded, true));
    }

    None
}

fn should_inject(target_exe: &Path, args: &[String]) -> bool {
    if args.iter().any(|a| a == "--onecord-disable") {
        return false;
    }
    let lower = target_exe.to_string_lossy().to_ascii_lowercase();
    if lower.contains("phoenix-") {
        return true;
    }
    if let Some(root) = target_exe.parent().and_then(|p| p.parent()) {
        return is_distribution_phoenix(root);
    }
    false
}

#[cfg(windows)]
fn launch_windows(
    target_exe: &Path,
    forwarded: &[String],
    inject_dll: Option<&Path>,
    is_ifeo: bool,
) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null;
    use windows_sys::Win32::Foundation::{CloseHandle, FALSE};
    use windows_sys::Win32::System::Diagnostics::Debug::{
        DebugActiveProcessStop, WriteProcessMemory,
    };
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows_sys::Win32::System::Memory::{
        VirtualAllocEx, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE,
    };
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, QueueUserAPC, ResumeThread, CREATE_SUSPENDED,
        DEBUG_ONLY_THIS_PROCESS, PROCESS_INFORMATION, STARTUPINFOW,
    };

    let to_wide = |s: &OsStr| -> Vec<u16> { s.encode_wide().chain(std::iter::once(0)).collect() };

    let mut cmd_line = quote_windows_arg(&target_exe.to_string_lossy());
    for a in forwarded {
        cmd_line.push(' ');
        cmd_line.push_str(&quote_windows_arg(a));
    }

    let app_w = to_wide(target_exe.as_os_str());
    let mut cmd_w = to_wide(OsStr::new(&cmd_line));
    let work_dir_w = target_exe.parent().map(|p| to_wide(p.as_os_str()));
    let work_dir_ptr = work_dir_w.as_ref().map_or(null(), |w| w.as_ptr());

    let mut si: STARTUPINFOW = unsafe { std::mem::zeroed() };
    si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
    let mut pi: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };

    let mut creation_flags = CREATE_SUSPENDED;
    if is_ifeo {
        creation_flags |= DEBUG_ONLY_THIS_PROCESS;
    }

    let ok = unsafe {
        CreateProcessW(
            app_w.as_ptr(),
            cmd_w.as_mut_ptr(),
            null(),
            null(),
            FALSE,
            creation_flags,
            null(),
            work_dir_ptr,
            &si,
            &mut pi,
        )
    };
    if ok == 0 {
        return Err("CreateProcessW failed".into());
    }

    if let Some(dll) = inject_dll {
        if dll.is_file() {
            let dll_w = to_wide(dll.as_os_str());
            let len = dll_w.len() * std::mem::size_of::<u16>();
            unsafe {
                let mem = VirtualAllocEx(
                    pi.hProcess,
                    null(),
                    len,
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_READWRITE,
                );
                if !mem.is_null() {
                    let mut written = 0usize;
                    if WriteProcessMemory(
                        pi.hProcess,
                        mem,
                        dll_w.as_ptr().cast(),
                        len,
                        &mut written,
                    ) != 0
                    {
                        let k32_w = to_wide(OsStr::new("kernel32.dll"));
                        let k32 = GetModuleHandleW(k32_w.as_ptr());
                        if !k32.is_null() {
                            if let Some(proc) = GetProcAddress(k32, b"LoadLibraryW\0".as_ptr()) {
                                let apc: unsafe extern "system" fn(usize) =
                                    std::mem::transmute(proc);
                                let _ = QueueUserAPC(Some(apc), pi.hThread, mem as usize);
                            }
                        }
                    }
                }
            }
        }
    }

    unsafe {
        if is_ifeo {
            let _ = DebugActiveProcessStop(pi.dwProcessId);
        }
        ResumeThread(pi.hThread);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    }
    Ok(())
}

#[cfg(not(windows))]
fn launch_windows(
    _t: &Path,
    _f: &[String],
    _d: Option<&Path>,
    _is_ifeo: bool,
) -> Result<(), String> {
    Err("Windows x64 only".into())
}

fn main() {
    std::hint::black_box(&ONECORD_SHIM_MARKER);

    let Some((target, forwarded, is_ifeo)) = resolve_target_and_args() else {
        return;
    };

    if let Ok(cur) = std::env::current_exe() {
        if cur == target || is_onecord_shim(&target) {
            return;
        }
    }

    let dll = dist_dir().join("onecord.dll");
    let inject = should_inject(&target, &forwarded).then_some(dll.as_path());
    let _ = launch_windows(&target, &forwarded, inject, is_ifeo);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_arg_quoting_handles_spaces_and_quotes() {
        assert_eq!(quote_windows_arg("--flag"), "--flag");
        assert_eq!(quote_windows_arg("hello world"), "\"hello world\"");
        assert_eq!(quote_windows_arg(r#"a"b"#), r#""a\"b""#);
        assert_eq!(quote_windows_arg(r"C:\My Path\"), r#""C:\My Path\\""#);
    }
}
