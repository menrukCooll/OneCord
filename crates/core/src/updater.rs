use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityManifest {
    pub onecord_version: String,
    pub supported_builds: BTreeMap<String, BuildEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildEntry {
    pub phoenix_version: String,
    pub discord_exe_sha256: String,
    pub notes: String,
}
