use onecord_core::config_store::{dist_dir, load_or_create, save};
use onecord_core::discovery::{discover_phoenix_installs, PhoenixInstallation};
use onecord_sdk::settings::InstallIntegrationMode;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

pub const NIKO_GIF_BYTES: &[u8] = include_bytes!("../../../assets/niko-roomba.gif");

const EMBEDDED_LAUNCHER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/embedded_launcher.exe"));
const EMBEDDED_DLL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/embedded_onecord.dll"));
const GITHUB_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/menrukCooll/OneCord/releases/latest";

#[derive(Debug, Clone)]
pub struct ActionReport {
    pub ok: bool,
    pub message: String,
}

pub fn kill_discord_processes() {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/F", "/IM", "Discord.exe"])
            .output();
        let _ = Command::new("taskkill")
            .args(["/F", "/IM", "_Discord.exe"])
            .output();
    }
}

/// Пробует скачать свежий onecord.dll с GitHub Releases (как VencordInstaller скачивает бандл).
/// Если релиза ещё нет или нет интернета — возвращает None, и используется встроенный модуль.
fn try_download_latest_dll_from_github() -> Option<(String, Vec<u8>)> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(4))
        .timeout_read(Duration::from_secs(12))
        .build();

    let resp = agent
        .get(GITHUB_LATEST_RELEASE_API)
        .set("User-Agent", "OneCordInstaller")
        .set("Accept", "application/vnd.github+json")
        .call()
        .ok()?;

    let json: serde_json::Value = serde_json::from_reader(resp.into_reader()).ok()?;
    let tag = json.get("tag_name")?.as_str()?.to_string();
    let assets = json.get("assets")?.as_array()?;

    for asset in assets {
        let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
        if name.eq_ignore_ascii_case("onecord.dll") {
            let dl_url = asset.get("browser_download_url")?.as_str()?;
            let bin_resp = agent
                .get(dl_url)
                .set("User-Agent", "OneCordInstaller")
                .call()
                .ok()?;
            let mut bytes = Vec::new();
            bin_resp
                .into_reader()
                .take(32 * 1024 * 1024)
                .read_to_end(&mut bytes)
                .ok()?;
            if bytes.starts_with(b"MZ") {
                return Some((tag, bytes));
            }
        }
    }
    None
}

fn resolve_launcher_bytes() -> Result<Vec<u8>, String> {
    if !EMBEDDED_LAUNCHER.is_empty() {
        return Ok(EMBEDDED_LAUNCHER.to_vec());
    }
    if let Ok(cur_exe) = std::env::current_exe() {
        if let Some(parent) = cur_exe.parent() {
            let adj = parent.join("onecord-launcher.exe");
            if adj.is_file() {
                return fs::read(&adj).map_err(|e| e.to_string());
            }
        }
    }
    Err("Встроенный загрузчик отсутствует в сборке.".into())
}

fn resolve_dll_bytes() -> Result<(Vec<u8>, Option<String>), String> {
    if let Some((tag, remote_dll)) = try_download_latest_dll_from_github() {
        return Ok((remote_dll, Some(tag)));
    }
    if !EMBEDDED_DLL.is_empty() {
        return Ok((EMBEDDED_DLL.to_vec(), None));
    }
    if let Ok(cur_exe) = std::env::current_exe() {
        if let Some(parent) = cur_exe.parent() {
            let adj = parent.join("onecord.dll");
            if adj.is_file() {
                return fs::read(&adj).map(|b| (b, None)).map_err(|e| e.to_string());
            }
        }
    }
    Err("Встроенный модуль onecord.dll отсутствует в сборке.".into())
}

pub fn deploy_dist_files() -> Result<Option<String>, String> {
    let dir = dist_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let assets_out = dir.join("assets");
    fs::create_dir_all(&assets_out).map_err(|e| e.to_string())?;
    fs::write(assets_out.join("niko-roomba.gif"), NIKO_GIF_BYTES).map_err(|e| e.to_string())?;

    let launcher_bytes = resolve_launcher_bytes()?;
    fs::write(dir.join("onecord-launcher.exe"), &launcher_bytes).map_err(|e| e.to_string())?;

    let (dll_bytes, remote_tag) = resolve_dll_bytes()?;
    fs::write(dir.join("onecord.dll"), &dll_bytes).map_err(|e| e.to_string())?;

    Ok(remote_tag)
}

#[cfg(windows)]
fn set_ifeo_redirect(launcher_path: &Path) -> Result<(), String> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let subkey =
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Discord.exe";
    let (key, _) = hklm
        .create_subkey(subkey)
        .map_err(|e| format!("Режим IFEO требует права администратора ({e})"))?;
    key.set_value("Debugger", &launcher_path.display().to_string())
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(windows)]
fn clear_ifeo_redirect() {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let subkey =
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Discord.exe";
    if let Ok(key) = hklm.open_subkey_with_flags(subkey, winreg::enums::KEY_SET_VALUE) {
        let _ = key.delete_value("Debugger");
    }
}

#[cfg(not(windows))]
fn set_ifeo_redirect(_p: &Path) -> Result<(), String> {
    Err("Windows only".into())
}
#[cfg(not(windows))]
fn clear_ifeo_redirect() {}

/// Установка без прав администратора (по принципу Vencord: app.asar -> _app.asar, здесь Discord.exe -> _Discord.exe).
pub fn install(target: &PhoenixInstallation, mode: InstallIntegrationMode) -> ActionReport {
    kill_discord_processes();

    let remote_tag = match deploy_dist_files() {
        Ok(tag) => tag,
        Err(e) => return ActionReport { ok: false, message: e },
    };

    if let Ok(mut cfg) = load_or_create() {
        cfg.integration_mode = mode;
        let _ = save(&cfg);
    }

    let source_note = match remote_tag {
        Some(tag) => format!("скачан релиз {tag} с GitHub"),
        None => format!("встроенный пакет v{}", onecord_sdk::APP_VERSION),
    };

    match mode {
        InstallIntegrationMode::UserShimVencordStyle => {
            // 1. Переименовываем оригинальный Discord.exe -> _Discord.exe (в %LOCALAPPDATA%, админ не нужен!)
            if target.exe_path.exists() && !target.backup_exe_path.exists() {
                if let Err(e) = fs::rename(&target.exe_path, &target.backup_exe_path) {
                    return ActionReport {
                        ok: false,
                        message: format!(
                            "Не удалось переименовать Discord.exe (закройте Discord вручную): {e}"
                        ),
                    };
                }
            } else if !target.backup_exe_path.exists() {
                return ActionReport {
                    ok: false,
                    message: "Не найден оригинальный Discord.exe в папке Phoenix.".into(),
                };
            }

            // 2. Копируем лёгкий загрузчик на место Discord.exe
            let launcher_src = dist_dir().join("onecord-launcher.exe");
            if let Err(e) = fs::copy(&launcher_src, &target.exe_path) {
                // Откат при ошибке
                let _ = fs::rename(&target.backup_exe_path, &target.exe_path);
                return ActionReport {
                    ok: false,
                    message: format!("Не удалось записать загрузчик OneCord: {e}"),
                };
            }

            ActionReport {
                ok: true,
                message: format!(
                    "OneCord установлен без прав админа ({source_note}) для Phoenix {}. Запускайте Discord как обычно!",
                    target.build_version
                ),
            }
        }
        InstallIntegrationMode::IfeoAdmin => {
            let launcher = dist_dir().join("onecord-launcher.exe");
            match set_ifeo_redirect(&launcher) {
                Ok(_) => ActionReport {
                    ok: true,
                    message: format!(
                        "OneCord установлен через IFEO ({source_note}) для Phoenix {}.",
                        target.build_version
                    ),
                },
                Err(e) => ActionReport { ok: false, message: e },
            }
        }
    }
}

/// Полностью удаляет OneCord и возвращает оригинальный Discord.exe (без прав администратора).
pub fn uninstall(target: Option<&PhoenixInstallation>) -> ActionReport {
    kill_discord_processes();
    clear_ifeo_redirect();

    if let Some(inst) = target {
        if inst.backup_exe_path.exists() {
            if inst.exe_path.exists() {
                let _ = fs::remove_file(&inst.exe_path);
            }
            if let Err(e) = fs::rename(&inst.backup_exe_path, &inst.exe_path) {
                return ActionReport {
                    ok: false,
                    message: format!("Не удалось вернуть оригинальный Discord.exe: {e}"),
                };
            }
        }
    }

    let dist = dist_dir();
    if dist.exists() {
        let _ = fs::remove_dir_all(&dist);
    }

    ActionReport {
        ok: true,
        message: "OneCord полностью удалён. Оригинальный Discord Phoenix восстановлен.".into(),
    }
}

pub fn repair(target: &PhoenixInstallation, mode: InstallIntegrationMode) -> ActionReport {
    install(target, mode)
}

pub fn check_updates() -> ActionReport {
    match try_download_latest_dll_from_github() {
        Some((tag, bytes)) => {
            let dir = dist_dir();
            let _ = fs::create_dir_all(&dir);
            match fs::write(dir.join("onecord.dll"), &bytes) {
                Ok(_) => ActionReport {
                    ok: true,
                    message: format!("Обновлено с GitHub Releases до версии {tag}!"),
                },
                Err(e) => ActionReport {
                    ok: false,
                    message: format!("Не удалось сохранить обновление: {e}"),
                },
            }
        }
        None => ActionReport {
            ok: true,
            message: format!(
                "Актуальная локальная версия OneCord v{} (новые релизы на GitHub пока не опубликованы).",
                onecord_sdk::APP_VERSION
            ),
        },
    }
}

pub fn find_all() -> Vec<PhoenixInstallation> {
    discover_phoenix_installs(None)
}
