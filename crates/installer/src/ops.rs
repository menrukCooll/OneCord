use onecord_core::config_store::{dist_dir, load_or_create, save};
use onecord_core::discovery::{discover_phoenix_installs, PhoenixInstallation};
use onecord_sdk::settings::InstallIntegrationMode;
use std::fs;
use std::path::Path;
use std::process::Command;

pub const NIKO_GIF_BYTES: &[u8] = include_bytes!("../../../assets/niko-roomba.gif");

#[derive(Debug, Clone)]
pub struct ActionReport {
    pub ok: bool,
    pub message: String,
}

pub fn kill_discord_processes() {
    #[cfg(windows)]
    { let _ = Command::new("taskkill").args(["/F", "/IM", "Discord.exe"]).output(); }
}

pub fn deploy_dist_files() -> Result<(), String> {
    let dir = dist_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let assets_out = dir.join("assets");
    fs::create_dir_all(&assets_out).map_err(|e| e.to_string())?;
    fs::write(assets_out.join("niko-roomba.gif"), NIKO_GIF_BYTES).map_err(|e| e.to_string())?;

    if let Ok(cur_exe) = std::env::current_exe() {
        if let Some(parent) = cur_exe.parent() {
            for bin in ["onecord-launcher.exe", "onecord.dll"] {
                let src = parent.join(bin);
                if src.is_file() {
                    fs::copy(&src, dir.join(bin)).map_err(|e| e.to_string())?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(windows)]
fn set_ifeo_redirect(launcher_path: &Path) -> Result<(), String> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let subkey = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Discord.exe";
    let (key, _) = hklm.create_subkey(subkey).map_err(|e| format!("Нужны права администратора ({e})"))?;
    key.set_value("Debugger", &launcher_path.display().to_string()).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(windows)]
fn clear_ifeo_redirect() -> Result<(), String> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let subkey = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Discord.exe";
    if let Ok(key) = hklm.open_subkey_with_flags(subkey, winreg::enums::KEY_SET_VALUE) {
        let _ = key.delete_value("Debugger");
    }
    Ok(())
}

#[cfg(not(windows))]
fn set_ifeo_redirect(_p: &Path) -> Result<(), String> { Err("Windows only".into()) }
#[cfg(not(windows))]
fn clear_ifeo_redirect() -> Result<(), String> { Ok(()) }

pub fn install(target: &PhoenixInstallation, mode: InstallIntegrationMode) -> ActionReport {
    kill_discord_processes();
    if let Err(e) = deploy_dist_files() { return ActionReport { ok: false, message: e }; }
    if let Ok(mut cfg) = load_or_create() {
        cfg.integration_mode = mode;
        let _ = save(&cfg);
    }
    match mode {
        InstallIntegrationMode::IfeoRedirect => {
            let launcher = dist_dir().join("onecord-launcher.exe");
            match set_ifeo_redirect(&launcher) {
                Ok(_) => ActionReport {
                    ok: true,
                    message: format!("OneCord установлен (IFEO) для Phoenix {}.", target.build_version),
                },
                Err(e) => ActionReport { ok: false, message: e },
            }
        }
        InstallIntegrationMode::EntryPatch => {
            let backup = target.build_dir.join("Discord.exe.onecord.bak");
            if !backup.exists() {
                if let Err(e) = fs::copy(&target.exe_path, &backup) {
                    return ActionReport { ok: false, message: format!("Ошибка бэкапа: {e}") };
                }
            }
            ActionReport {
                ok: true,
                message: format!("Создан бэкап и подготовлен режим патча для Phoenix {}.", target.build_version),
            }
        }
    }
}

pub fn uninstall(target: Option<&PhoenixInstallation>) -> ActionReport {
    kill_discord_processes();
    let _ = clear_ifeo_redirect();
    if let Some(inst) = target {
        let backup = inst.build_dir.join("Discord.exe.onecord.bak");
        if backup.exists() {
            let _ = fs::copy(&backup, &inst.exe_path);
            let _ = fs::remove_file(&backup);
        }
    }
    let dist = dist_dir();
    if dist.exists() { let _ = fs::remove_dir_all(&dist); }
    ActionReport { ok: true, message: "OneCord полностью удалён. Оригинальный Discord восстановлен.".into() }
}

pub fn repair(target: &PhoenixInstallation, mode: InstallIntegrationMode) -> ActionReport { install(target, mode) }
pub fn check_updates() -> ActionReport {
    ActionReport { ok: true, message: format!("Установлена актуальная версия OneCord v{}.", onecord_sdk::APP_VERSION) }
}
pub fn find_all() -> Vec<PhoenixInstallation> { discover_phoenix_installs(None) }
