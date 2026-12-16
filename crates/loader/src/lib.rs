use std::panic;
use std::sync::atomic::{AtomicBool, Ordering};

static INITIALIZED: AtomicBool = AtomicBool::new(false);

fn safe_mode_requested() -> bool {
    std::env::args().any(|a| a == "--onecord-safe-mode")
        || std::env::var("ONECORD_SAFE_MODE").ok().as_deref() == Some("1")
}

pub fn bootstrap_onecord() {
    if INITIALIZED.swap(true, Ordering::SeqCst) { return; }
    let _ = panic::catch_unwind(|| {
        let _ = onecord_core::initialize_in_process(safe_mode_requested());
    });
}

pub fn teardown_onecord() {
    let _ = panic::catch_unwind(onecord_core::shutdown_in_process);
}

#[cfg(windows)]
mod win_entry {
    use super::*;
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::{BOOL, HINSTANCE, TRUE};
    use windows_sys::Win32::System::LibraryLoader::DisableThreadLibraryCalls;
    use windows_sys::Win32::System::SystemServices::{DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH};

    /// # Safety
    /// Точка входа Windows DLL (вызывается при APC LoadLibraryW).
    /// Инициализация выносится в отдельный поток во избежание loader lock deadlock.
    #[no_mangle]
    pub unsafe extern "system" fn DllMain(
        module: HINSTANCE,
        call_reason: u32,
        _reserved: *mut c_void,
    ) -> BOOL {
        match call_reason {
            DLL_PROCESS_ATTACH => {
                let _ = DisableThreadLibraryCalls(module);
                let _ = std::thread::Builder::new().name("onecord-init".into()).spawn(bootstrap_onecord);
            }
            DLL_PROCESS_DETACH => teardown_onecord(),
            _ => {}
        }
        TRUE
    }
}
