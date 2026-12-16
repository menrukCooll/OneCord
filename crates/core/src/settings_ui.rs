#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OneCordSettingsTab {
    OneCord,
    Plugins,
    Themes,
    Updater,
    BackupAndRestore,
}

impl OneCordSettingsTab {
    pub const ALL: &'static [Self] = &[
        Self::OneCord, Self::Plugins, Self::Themes, Self::Updater, Self::BackupAndRestore,
    ];
    pub const fn label(self) -> &'static str {
        match self {
            Self::OneCord => "OneCord",
            Self::Plugins => "Plugins",
            Self::Themes => "Themes",
            Self::Updater => "Updater",
            Self::BackupAndRestore => "Backup & Restore",
        }
    }
}
