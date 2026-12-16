use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct PhoenixInstallation {
    pub discord_root: PathBuf,
    pub build_dir: PathBuf,
    pub build_version: String,
    pub exe_path: PathBuf,
    pub backup_exe_path: PathBuf,
    pub distribution_is_phoenix: bool,
    pub is_installed: bool,
}

#[derive(Debug, Deserialize)]
struct LauncherSettingsToml {
    distribution: Option<String>,
}

pub fn default_discord_root() -> Option<PathBuf> {
    let local = std::env::var("LOCALAPPDATA").ok()?;
    let root = PathBuf::from(local).join("Discord");
    root.is_dir().then_some(root)
}

pub fn is_distribution_phoenix(discord_root: &Path) -> bool {
    let Ok(raw) = fs::read_to_string(discord_root.join("launcher_settings.toml")) else {
        return false;
    };
    let Ok(parsed) = toml::from_str::<LauncherSettingsToml>(&raw) else {
        return false;
    };
    parsed
        .distribution
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case("phoenix"))
        .unwrap_or(false)
}

/// Находит установленные билды %LOCALAPPDATA%\Discord\phoenix-* (работает от обычного пользователя без прав админа).
pub fn discover_phoenix_installs(root_override: Option<&Path>) -> Vec<PhoenixInstallation> {
    let Some(discord_root) = root_override
        .map(Path::to_path_buf)
        .or_else(default_discord_root)
    else {
        return Vec::new();
    };
    let dist_phoenix = is_distribution_phoenix(&discord_root);
    let mut installs = Vec::new();

    if let Ok(entries) = fs::read_dir(&discord_root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if let Some(version) = name.strip_prefix("phoenix-") {
                let exe_path = path.join("Discord.exe");
                let backup_exe_path = path.join("_Discord.exe");
                if exe_path.is_file() || backup_exe_path.is_file() {
                    let is_installed = backup_exe_path.is_file();
                    installs.push(PhoenixInstallation {
                        discord_root: discord_root.clone(),
                        build_dir: path,
                        build_version: version.to_string(),
                        exe_path,
                        backup_exe_path,
                        distribution_is_phoenix: dist_phoenix,
                        is_installed,
                    });
                }
            }
        }
    }

    installs.sort_by(|a, b| b.build_version.cmp(&a.build_version));
    installs
}

pub fn detect_current_build_from_exe() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let parent = exe.parent()?.file_name()?.to_str()?;
    parent.strip_prefix("phoenix-").map(ToOwned::to_owned)
}

pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}
