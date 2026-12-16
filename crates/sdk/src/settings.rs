use crate::catalog::builtin_plugins;
use crate::theme::BannerStyleMode;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum InstallIntegrationMode {
    /// По умолчанию (как Vencord): подмена Discord.exe -> _Discord.exe внутри %LOCALAPPDATA%\Discord\phoenix-*.
    /// Не требует прав администратора (UAC) и не трогает реестр Windows.
    #[default]
    UserShimVencordStyle,
    /// Опциональный режим: глобальный IFEO-редирект в реестре (требует права администратора один раз).
    IfeoAdmin,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginToggleState {
    pub enabled: bool,
    #[serde(default)]
    pub options: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OneCordSettings {
    pub schema_version: u32,
    pub banner_style: BannerStyleMode,
    pub enable_custom_themes: bool,
    pub enable_dev_tools: bool,
    pub safe_mode: bool,
    pub manual_updates_only: bool,
    pub integration_mode: InstallIntegrationMode,
    pub message_logger_max_entries: usize,
    pub plugins: BTreeMap<String, PluginToggleState>,
}

impl Default for OneCordSettings {
    fn default() -> Self {
        let mut plugins = BTreeMap::new();
        for desc in builtin_plugins() {
            plugins.insert(
                desc.id,
                PluginToggleState {
                    enabled: desc.default_enabled,
                    options: BTreeMap::new(),
                },
            );
        }
        Self {
            schema_version: 3,
            banner_style: BannerStyleMode::Monochrome,
            enable_custom_themes: false,
            enable_dev_tools: false,
            safe_mode: false,
            manual_updates_only: true,
            integration_mode: InstallIntegrationMode::UserShimVencordStyle,
            message_logger_max_entries: 1000,
            plugins,
        }
    }
}
