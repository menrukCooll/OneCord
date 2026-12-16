use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PluginPermission {
    Gateway,
    GatewaySend,
    Discord,
    Http,
    Messages,
    Hooks,
    Ui,
    Themes,
    Commands,
}

impl PluginPermission {
    pub fn parse(token: &str) -> Option<Self> {
        match token.trim().to_ascii_lowercase().as_str() {
            "gateway" => Some(Self::Gateway),
            "gateway-send" => Some(Self::GatewaySend),
            "discord" => Some(Self::Discord),
            "http" => Some(Self::Http),
            "messages" => Some(Self::Messages),
            "hooks" => Some(Self::Hooks),
            "ui" => Some(Self::Ui),
            "themes" => Some(Self::Themes),
            "commands" => Some(Self::Commands),
            _ => None,
        }
    }
}

pub fn parse_permissions_header(source: &str) -> BTreeSet<PluginPermission> {
    let mut set = BTreeSet::new();
    for line in source.lines().take(30) {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("// @permissions") {
            for token in rest.split(|c: char| c == ',' || c.is_whitespace()) {
                if let Some(perm) = PluginPermission::parse(token) {
                    set.insert(perm);
                }
            }
        }
    }
    set
}
