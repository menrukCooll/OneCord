use onecord_sdk::permissions::{parse_permissions_header, PluginPermission};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("Ошибка чтения плагина: {0}")]
    Io(#[from] std::io::Error),
    #[error("QuickJS не включён в сборке")]
    QuickJsDisabled,
}

#[derive(Debug, Clone)]
pub struct LoadedJsPlugin {
    pub path: PathBuf,
    pub name: String,
    pub permissions: BTreeSet<PluginPermission>,
    pub source: String,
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
            let permissions = parse_permissions_header(&source);
            let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unnamed").to_string();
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
