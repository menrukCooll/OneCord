use crate::permissions::PluginPermission;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PluginCategory {
    Core,
    Privacy,
    Messages,
    Nitro,
    Interface,
    Utility,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginDescriptor {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: PluginCategory,
    pub permissions: BTreeSet<PluginPermission>,
    pub default_enabled: bool,
    pub required: bool,
}
