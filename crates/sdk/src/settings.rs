use crate::catalog::builtin_plugins;
use crate::i18n::AppLanguage;
use crate::theme::BannerStyleMode;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum InstallIntegrationMode {
    #[default]
    UserShimVencordStyle,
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
    #[serde(default)]
    pub language: AppLanguage,
    #[serde(default)]
    pub language_selected: bool,
    pub banner_style: BannerStyleMode,
    pub enable_custom_themes: bool,
    pub enable_dev_tools: bool,
    pub safe_mode: bool,
    pub manual_updates_only: bool,
    #[serde(default = "default_true")]
    pub strict_anti_ban_guard: bool,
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
            schema_version: 5,
            language: AppLanguage::Ru,
            language_selected: false,
            banner_style: BannerStyleMode::Monochrome,
            enable_custom_themes: false,
            enable_dev_tools: false,
            safe_mode: false,
            manual_updates_only: true,
            strict_anti_ban_guard: true,
            integration_mode: InstallIntegrationMode::UserShimVencordStyle,
            message_logger_max_entries: 1000,
            plugins,
        }
    }
}
