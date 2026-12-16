use crate::error::CoreResult;
use onecord_sdk::settings::OneCordSettings;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

pub fn onecord_appdata_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("OneCord");
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        return PathBuf::from(profile).join("AppData").join("Roaming").join("OneCord");
    }
    PathBuf::from(".onecord")
}

pub fn dist_dir() -> PathBuf { onecord_appdata_dir().join("dist") }
pub fn plugins_dir() -> PathBuf { onecord_appdata_dir().join("plugins") }
pub fn themes_dir() -> PathBuf { onecord_appdata_dir().join("themes") }
pub fn logs_dir() -> PathBuf { onecord_appdata_dir().join("logs") }
pub fn settings_path() -> PathBuf { onecord_appdata_dir().join("settings.json") }

pub fn load_or_create() -> CoreResult<OneCordSettings> {
    fs::create_dir_all(onecord_appdata_dir())?;
    fs::create_dir_all(plugins_dir())?;
    fs::create_dir_all(themes_dir())?;
    fs::create_dir_all(logs_dir())?;

    let path = settings_path();
    if path.exists() {
        let raw = fs::read_to_string(&path)?;
        if let Ok(mut parsed) = serde_json::from_str::<OneCordSettings>(&raw) {
            for desc in onecord_sdk::catalog::builtin_plugins() {
                if desc.required {
                    parsed
                        .plugins
                        .entry(desc.id)
                        .and_modify(|p| p.enabled = true)
                        .or_insert(onecord_sdk::settings::PluginToggleState {
                            enabled: true,
                            options: Default::default(),
                        });
                }
            }
            return Ok(parsed);
        }
        let backup = path.with_extension("json.corrupt.bak");
        let _ = fs::copy(&path, &backup);
    }
    let defaults = OneCordSettings::default();
    save(&defaults)?;
    Ok(defaults)
}

pub fn save(settings: &OneCordSettings) -> CoreResult<()> {
    fs::create_dir_all(onecord_appdata_dir())?;
    let json = serde_json::to_string_pretty(settings)?;
    let target = settings_path();
    let tmp = target.with_extension("json.tmp");
    fs::write(&tmp, &json)?;

    for attempt in 0..5 {
        match fs::rename(&tmp, &target) {
            Ok(()) => return Ok(()),
            Err(_) if attempt < 4 => thread::sleep(Duration::from_millis(60)),
            Err(_) => {
                fs::write(&target, &json)?;
                let _ = fs::remove_file(&tmp);
                return Ok(());
            }
        }
    }
    Ok(())
}

pub fn export_backup(dest: &Path) -> CoreResult<()> {
    let settings = load_or_create()?;
    fs::write(dest, serde_json::to_string_pretty(&settings)?)?;
    Ok(())
}

pub fn import_backup(src: &Path) -> CoreResult<OneCordSettings> {
    let raw = fs::read_to_string(src)?;
    let parsed: OneCordSettings = serde_json::from_str(&raw)?;
    save(&parsed)?;
    Ok(parsed)
}
