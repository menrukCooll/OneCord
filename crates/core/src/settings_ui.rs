use onecord_sdk::i18n::{AppLanguage, SettingsStrings};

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
        Self::OneCord,
        Self::Plugins,
        Self::Themes,
        Self::Updater,
        Self::BackupAndRestore,
    ];

    pub const fn label(self, lang: AppLanguage) -> &'static str {
        let s = SettingsStrings::for_lang(lang);
        match self {
            Self::OneCord => s.tab_onecord,
            Self::Plugins => s.tab_plugins,
            Self::Themes => s.tab_themes,
            Self::Updater => s.tab_updater,
            Self::BackupAndRestore => s.tab_backup,
        }
    }
}
