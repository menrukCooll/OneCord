use onecord_core::config_store::{dist_dir, load_or_create, save};
use onecord_core::discovery::{discover_phoenix_installs, is_onecord_shim, PhoenixInstallation};
use onecord_sdk::i18n::AppLanguage;
use onecord_sdk::settings::InstallIntegrationMode;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::thread;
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

pub fn load_language_state() -> (AppLanguage, bool) {
    match load_or_create() {
        Ok(cfg) => (cfg.language, cfg.language_selected),
        Err(_) => (AppLanguage::Ru, false),
    }
}

pub fn save_language(lang: AppLanguage) {
    if let Ok(mut cfg) = load_or_create() {
        cfg.language = lang;
        cfg.language_selected = true;
        let _ = save(&cfg);
    }
}

pub fn kill_discord_processes() {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("taskkill")
            .args(["/F", "/IM", "Discord.exe"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        let _ = Command::new("taskkill")
            .args(["/F", "/IM", "_Discord.exe"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        thread::sleep(Duration::from_millis(350));
    }
}

fn retry_fs<F, T>(mut op: F) -> std::io::Result<T>
where
    F: FnMut() -> std::io::Result<T>,
{
    let mut last_err = None;
    for attempt in 0..10 {
        match op() {
            Ok(v) => return Ok(v),
            Err(e) => {
                last_err = Some(e);
                if attempt < 9 {
                    thread::sleep(Duration::from_millis(160));
                }
            }
        }
    }
    Err(last_err.unwrap_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, "IO failed")))
}

fn write_atomic_pe(dest: &Path, bytes: &[u8], lang: AppLanguage) -> Result<(), String> {
    if !bytes.starts_with(b"MZ") {
        return Err(match lang {
            AppLanguage::Ru => format!("Файл {} повреждён (некорректный PE-заголовок).", dest.display()),
            AppLanguage::En => format!("File {} is corrupted (invalid PE header).", dest.display()),
        });
    }
    let tmp = dest.with_extension("tmp");
    fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    retry_fs(|| fs::rename(&tmp, dest))
        .or_else(|_| {
            let res = retry_fs(|| fs::write(dest, bytes));
            let _ = fs::remove_file(&tmp);
            res
        })
        .map_err(|e| match lang {
            AppLanguage::Ru => format!("Не удалось записать {} (файл занят): {e}", dest.display()),
            AppLanguage::En => format!("Failed to write {} (file in use): {e}", dest.display()),
        })
}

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

fn resolve_launcher_bytes(lang: AppLanguage) -> Result<Vec<u8>, String> {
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
    Err(match lang {
        AppLanguage::Ru => "Встроенный загрузчик отсутствует в сборке.".into(),
        AppLanguage::En => "Embedded launcher payload is missing from this build.".into(),
    })
}

fn resolve_dll_bytes(lang: AppLanguage) -> Result<(Vec<u8>, Option<String>), String> {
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
    Err(match lang {
        AppLanguage::Ru => "Встроенный модуль onecord.dll отсутствует в сборке.".into(),
        AppLanguage::En => "Embedded onecord.dll payload is missing from this build.".into(),
    })
}

pub fn deploy_dist_files(lang: AppLanguage) -> Result<Option<String>, String> {
    let dir = dist_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let assets_out = dir.join("assets");
    fs::create_dir_all(&assets_out).map_err(|e| e.to_string())?;
    let _ = fs::write(assets_out.join("niko-roomba.gif"), NIKO_GIF_BYTES);

    let launcher_bytes = resolve_launcher_bytes(lang)?;
    write_atomic_pe(&dir.join("onecord-launcher.exe"), &launcher_bytes, lang)?;

    let (dll_bytes, remote_tag) = resolve_dll_bytes(lang)?;
    write_atomic_pe(&dir.join("onecord.dll"), &dll_bytes, lang)?;

    Ok(remote_tag)
}

#[cfg(windows)]
fn set_ifeo_redirect(launcher_path: &Path, lang: AppLanguage) -> Result<(), String> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let subkey =
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\Discord.exe";
    let (key, _) = hklm.create_subkey(subkey).map_err(|e| match lang {
        AppLanguage::Ru => format!("Режим IFEO требует права администратора ({e})"),
        AppLanguage::En => format!("IFEO mode requires Administrator privileges ({e})"),
    })?;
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
fn set_ifeo_redirect(_p: &Path, _lang: AppLanguage) -> Result<(), String> {
    Err("Windows only".into())
}
#[cfg(not(windows))]
fn clear_ifeo_redirect() {}

pub fn install(
    target: &PhoenixInstallation,
    mode: InstallIntegrationMode,
    lang: AppLanguage,
) -> ActionReport {
    kill_discord_processes();

    let remote_tag = match deploy_dist_files(lang) {
        Ok(tag) => tag,
        Err(e) => return ActionReport { ok: false, message: e },
    };

    if let Ok(mut cfg) = load_or_create() {
        cfg.integration_mode = mode;
        cfg.strict_anti_ban_guard = true;
        cfg.language = lang;
        cfg.language_selected = true;
        let _ = save(&cfg);
    }

    let source_note = match (remote_tag, lang) {
        (Some(tag), AppLanguage::Ru) => format!("скачан релиз {tag} с GitHub"),
        (Some(tag), AppLanguage::En) => format!("downloaded release {tag} from GitHub"),
        (None, AppLanguage::Ru) => format!("встроенный пакет v{}", onecord_sdk::APP_VERSION),
        (None, AppLanguage::En) => format!("bundled package v{}", onecord_sdk::APP_VERSION),
    };

    match mode {
        InstallIntegrationMode::UserShimVencordStyle => {
            let exe_exists = target.exe_path.is_file();
            let exe_is_shim = exe_exists && is_onecord_shim(&target.exe_path);
            let backup_valid =
                target.backup_exe_path.is_file() && !is_onecord_shim(&target.backup_exe_path);

            if exe_exists && !exe_is_shim {
                if target.backup_exe_path.exists() {
                    let _ = retry_fs(|| fs::remove_file(&target.backup_exe_path));
                }
                if let Err(e) = retry_fs(|| fs::rename(&target.exe_path, &target.backup_exe_path)) {
                    return ActionReport {
                        ok: false,
                        message: match lang {
                            AppLanguage::Ru => format!(
                                "Не удалось переименовать Discord.exe (закройте Discord вручную): {e}"
                            ),
                            AppLanguage::En => format!(
                                "Failed to rename Discord.exe (please close Discord manually): {e}"
                            ),
                        },
                    };
                }
            } else if !backup_valid {
                return ActionReport {
                    ok: false,
                    message: match lang {
                        AppLanguage::Ru => "Оригинальный Discord.exe не найден или повреждён. Переустановите Discord Phoenix.".into(),
                        AppLanguage::En => "Original Discord.exe is missing or corrupted. Please reinstall Discord Phoenix.".into(),
                    },
                };
            }

            let launcher_src = dist_dir().join("onecord-launcher.exe");
            if let Err(e) = retry_fs(|| fs::copy(&launcher_src, &target.exe_path)) {
                if !target.exe_path.exists() && target.backup_exe_path.exists() {
                    let _ = fs::rename(&target.backup_exe_path, &target.exe_path);
                }
                return ActionReport {
                    ok: false,
                    message: match lang {
                        AppLanguage::Ru => format!("Не удалось записать загрузчик OneCord: {e}"),
                        AppLanguage::En => format!("Failed to write OneCord launcher: {e}"),
                    },
                };
            }

            ActionReport {
                ok: true,
                message: match lang {
                    AppLanguage::Ru => format!(
                        "OneCord установлен без прав админа ({source_note}) для Phoenix {}. Защита NoTrack активна.",
                        target.build_version
                    ),
                    AppLanguage::En => format!(
                        "OneCord installed without Admin ({source_note}) for Phoenix {}. NoTrack protection active.",
                        target.build_version
                    ),
                },
            }
        }
        InstallIntegrationMode::IfeoAdmin => {
            let launcher = dist_dir().join("onecord-launcher.exe");
            match set_ifeo_redirect(&launcher, lang) {
                Ok(_) => ActionReport {
                    ok: true,
                    message: match lang {
                        AppLanguage::Ru => format!(
                            "OneCord установлен через IFEO ({source_note}) для Phoenix {}.",
                            target.build_version
                        ),
                        AppLanguage::En => format!(
                            "OneCord installed via IFEO ({source_note}) for Phoenix {}.",
                            target.build_version
                        ),
                    },
                },
                Err(e) => ActionReport { ok: false, message: e },
            }
        }
    }
}

pub fn uninstall(target: Option<&PhoenixInstallation>, lang: AppLanguage) -> ActionReport {
    kill_discord_processes();
    clear_ifeo_redirect();

    let mut targets: Vec<PhoenixInstallation> = discover_phoenix_installs(None);
    if let Some(selected) = target {
        if !targets.iter().any(|t| t.build_dir == selected.build_dir) {
            targets.push(selected.clone());
        }
    }

    let mut restored_count = 0usize;
    for inst in &targets {
        if inst.backup_exe_path.is_file() && !is_onecord_shim(&inst.backup_exe_path) {
            if inst.exe_path.exists() {
                if let Err(e) = retry_fs(|| fs::remove_file(&inst.exe_path)) {
                    return ActionReport {
                        ok: false,
                        message: match lang {
                            AppLanguage::Ru => {
                                format!("Не удалось удалить загрузчик в {}: {e}", inst.build_version)
                            }
                            AppLanguage::En => {
                                format!("Failed to remove launcher in {}: {e}", inst.build_version)
                            }
                        },
                    };
                }
            }
            if let Err(e) = retry_fs(|| fs::rename(&inst.backup_exe_path, &inst.exe_path)) {
                return ActionReport {
                    ok: false,
                    message: match lang {
                        AppLanguage::Ru => format!("Не удалось вернуть оригинальный Discord.exe: {e}"),
                        AppLanguage::En => format!("Failed to restore original Discord.exe: {e}"),
                    },
                };
            }
            restored_count += 1;
        }
    }

    let dist = dist_dir();
    if dist.exists() {
        let _ = retry_fs(|| fs::remove_dir_all(&dist));
    }

    ActionReport {
        ok: true,
        message: match lang {
            AppLanguage::Ru => {
                if restored_count > 0 {
                    format!("OneCord полностью удалён. Восстановлено сборок Phoenix: {restored_count}.")
                } else {
                    "OneCord полностью удалён. Оригинальный Discord Phoenix восстановлен.".into()
                }
            }
            AppLanguage::En => {
                if restored_count > 0 {
                    format!("OneCord uninstalled. Restored Phoenix builds: {restored_count}.")
                } else {
                    "OneCord completely uninstalled. Original Discord Phoenix restored.".into()
                }
            }
        },
    }
}

pub fn repair(
    target: &PhoenixInstallation,
    mode: InstallIntegrationMode,
    lang: AppLanguage,
) -> ActionReport {
    install(target, mode, lang)
}

pub fn check_updates(lang: AppLanguage) -> ActionReport {
    match try_download_latest_dll_from_github() {
        Some((tag, bytes)) => {
            kill_discord_processes();
            let dir = dist_dir();
            let _ = fs::create_dir_all(&dir);
            match write_atomic_pe(&dir.join("onecord.dll"), &bytes, lang) {
                Ok(_) => ActionReport {
                    ok: true,
                    message: match lang {
                        AppLanguage::Ru => format!("Обновлено с GitHub Releases до версии {tag}!"),
                        AppLanguage::En => format!("Updated from GitHub Releases to {tag}!"),
                    },
                },
                Err(e) => ActionReport {
                    ok: false,
                    message: match lang {
                        AppLanguage::Ru => format!("Не удалось сохранить обновление: {e}"),
                        AppLanguage::En => format!("Failed to save update: {e}"),
                    },
                },
            }
        }
        None => ActionReport {
            ok: true,
            message: match lang {
                AppLanguage::Ru => format!(
                    "Актуальная локальная версия OneCord v{} (новые релизы на GitHub пока не опубликованы).",
                    onecord_sdk::APP_VERSION
                ),
                AppLanguage::En => format!(
                    "OneCord v{} is up to date (no newer GitHub Releases published yet).",
                    onecord_sdk::APP_VERSION
                ),
            },
        },
    }
}

pub fn find_all() -> Vec<PhoenixInstallation> {
    discover_phoenix_installs(None)
}
