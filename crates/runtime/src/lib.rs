use onecord_sdk::permissions::{parse_permissions_header, PluginPermission};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("Plugin read error: {0}")]
    Io(#[from] std::io::Error),
    #[error("QuickJS is disabled in this build")]
    QuickJsDisabled,
    #[error("Plugin blocked by OneCord safety policy: {0}")]
    BlockedBySafety(String),
}

#[derive(Debug, Clone)]
pub struct LoadedJsPlugin {
    pub path: PathBuf,
    pub name: String,
    pub permissions: BTreeSet<PluginPermission>,
    pub source: String,
}

pub fn audit_js_plugin_source(name: &str, source: &str) -> Result<(), RuntimeError> {
    let lower = source.to_ascii_lowercase();
    const BLOCKED_PATTERNS: &[(&str, &str)] = &[
        ("localstorage.getitem(\"token\"", "token access"),
        ("localstorage.getitem('token'", "token access"),
        ("/api/v9/auth/", "auth endpoint"),
        ("/messages/bulk-delete", "bulk delete"),
    ];
    for (pat, reason) in BLOCKED_PATTERNS {
        if lower.contains(pat) {
            return Err(RuntimeError::BlockedBySafety(format!("{name}: {reason}")));
        }
    }
    Ok(())
}

#[derive(Default)]
pub struct LazyJsRuntime {
    plugins: Vec<LoadedJsPlugin>,
    vm_started: bool,
}

impl LazyJsRuntime {
    pub fn scan_plugins_dir(&mut self, dir: &Path) -> Result<usize, RuntimeError> {
        self.plugins.clear();
        if !dir.is_dir() { return Ok(0); }
        for entry in fs::read_dir(dir)?.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("js") { continue; }
            let source = fs::read_to_string(&path)?;
            let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unnamed").to_string();
            if audit_js_plugin_source(&name, &source).is_err() {
                continue;
            }
            let permissions = parse_permissions_header(&source);
            self.plugins.push(LoadedJsPlugin { path, name, permissions, source });
        }
        Ok(self.plugins.len())
    }

    pub fn ensure_started_if_needed(&mut self) -> Result<bool, RuntimeError> {
        if self.plugins.is_empty() { return Ok(false); }
        if self.vm_started { return Ok(true); }
        #[cfg(feature = "quickjs")]
        {
            let _rt = rquickjs::Runtime::new().map_err(|_| RuntimeError::QuickJsDisabled)?;
            self.vm_started = true;
            Ok(true)
        }
        #[cfg(not(feature = "quickjs"))]
        {
            Err(RuntimeError::QuickJsDisabled)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_token_stealer_plugin() {
        let evil = "const t = localStorage.getItem('token');";
        assert!(audit_js_plugin_source("evil", evil).is_err());
        let ok = "export const permissions = [\"messages\"];\nexport function start() {}";
        assert!(audit_js_plugin_source("ok", ok).is_ok());
    }
}
