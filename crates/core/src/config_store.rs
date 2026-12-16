use crate::error::CoreResult;
use onecord_sdk::settings::OneCordSettings;
use std::fs;
use std::path::{Path, PathBuf};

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
        if let Ok(parsed) = serde_json::from_str::<OneCordSettings>(&raw) {
            return Ok(parsed);
        }
    }
    let defaults = OneCordSettings::default();
    save(&defaults)?;
    Ok(defaults)
}

pub fn save(settings: &OneCordSettings) -> CoreResult<()> {
    fs::create_dir_all(onecord_appdata_dir())?;
    let json = serde_json::to_string_pretty(settings)?;
    let tmp = settings_path().with_extension("json.tmp");
    fs::write(&tmp, &json)?;
    fs::rename(&tmp, settings_path())?;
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
