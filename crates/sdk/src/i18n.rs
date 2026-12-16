use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AppLanguage {
    #[default]
    Ru,
    En,
}

impl AppLanguage {
    pub const ALL: &'static [Self] = &[Self::Ru, Self::En];

    pub const fn code(self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Self::Ru => "Русский",
            Self::En => "English",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Ru => "RU",
            Self::En => "EN",
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::Ru => Self::En,
            Self::En => Self::Ru,
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let lower_ascii = trimmed.to_ascii_lowercase();
        let lower_uni = trimmed.to_lowercase();
        match lower_ascii.as_str() {
            "ru" | "rus" | "russian" => return Some(Self::Ru),
            "en" | "eng" | "english" => return Some(Self::En),
            _ => {}
        }
        match lower_uni.as_str() {
            "русский" => Some(Self::Ru),
            "английский" => Some(Self::En),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct InstallerStrings {
    pub window_title: &'static str,
    pub subtitle_prefix: &'static str,
    pub niko_hover: &'static str,
    pub welcome_title: &'static str,
    pub welcome_hint: &'static str,
    pub select_install: &'static str,
    pub not_found_list: &'static str,
    pub not_found_status: &'static str,
    pub badge_installed: &'static str,
    pub badge_clean: &'static str,
    pub status_installed: &'static str,
    pub status_ready: &'static str,
    pub status_found_prefix: &'static str,
    pub mode_label: &'static str,
    pub mode_no_admin: &'static str,
    pub mode_ifeo: &'static str,
    pub language_label: &'static str,
    pub btn_install: &'static str,
    pub btn_uninstall: &'static str,
    pub btn_repair: &'static str,
    pub btn_update: &'static str,
    pub busy_install: &'static str,
    pub busy_uninstall: &'static str,
    pub busy_repair: &'static str,
    pub busy_update: &'static str,
    pub err_no_phoenix: &'static str,
}

pub const INSTALLER_RU: InstallerStrings = InstallerStrings {
    window_title: "OneCord Installer",
    subtitle_prefix: "Discord Phoenix • v",
    niko_hover: "Нажми: Ч/Б <-> OneShot (только баннер)",
    welcome_title: "Выберите язык / Choose language",
    welcome_hint: "Язык можно изменить позже в установщике и в настройках OneCord.",
    select_install: "Выберите установку Discord Phoenix:",
    not_found_list: "Установки phoenix-* не найдены",
    not_found_status: "Discord Phoenix не найден в %LOCALAPPDATA%\\Discord\\phoenix-*",
    badge_installed: "[Установлен]",
    badge_clean: "[Чистый]",
    status_installed: "OneCord установлен",
    status_ready: "Готов к установке",
    status_found_prefix: "Найден Discord Phoenix",
    mode_label: "Режим:",
    mode_no_admin: "Без админа (как Vencord)",
    mode_ifeo: "IFEO (нужен админ)",
    language_label: "Язык:",
    btn_install: "Установить",
    btn_uninstall: "Удалить",
    btn_repair: "Восстановить",
    btn_update: "Обновить",
    busy_install: "Установка OneCord...",
    busy_uninstall: "Удаление OneCord...",
    busy_repair: "Восстановление OneCord...",
    busy_update: "Проверка обновлений на GitHub...",
    err_no_phoenix: "Discord Phoenix не найден.",
};

pub const INSTALLER_EN: InstallerStrings = InstallerStrings {
    window_title: "OneCord Installer",
    subtitle_prefix: "Discord Phoenix • v",
    niko_hover: "Click: B&W <-> OneShot (banner only)",
    welcome_title: "Choose language / Выберите язык",
    welcome_hint: "You can change the language later in the installer and in OneCord settings.",
    select_install: "Select Discord Phoenix installation:",
    not_found_list: "No phoenix-* installations found",
    not_found_status: "Discord Phoenix not found in %LOCALAPPDATA%\\Discord\\phoenix-*",
    badge_installed: "[Installed]",
    badge_clean: "[Clean]",
    status_installed: "OneCord installed",
    status_ready: "Ready to install",
    status_found_prefix: "Found Discord Phoenix",
    mode_label: "Mode:",
    mode_no_admin: "No Admin (Vencord-style)",
    mode_ifeo: "IFEO (Admin)",
    language_label: "Language:",
    btn_install: "Install",
    btn_uninstall: "Uninstall",
    btn_repair: "Repair",
    btn_update: "Update",
    busy_install: "Installing OneCord...",
    busy_uninstall: "Uninstalling OneCord...",
    busy_repair: "Repairing OneCord...",
    busy_update: "Checking GitHub for updates...",
    err_no_phoenix: "Discord Phoenix not found.",
};

impl InstallerStrings {
    pub const fn for_lang(lang: AppLanguage) -> &'static Self {
        match lang {
            AppLanguage::Ru => &INSTALLER_RU,
            AppLanguage::En => &INSTALLER_EN,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SettingsStrings {
    pub section_title: &'static str,
    pub tab_onecord: &'static str,
    pub tab_plugins: &'static str,
    pub tab_themes: &'static str,
    pub tab_updater: &'static str,
    pub tab_backup: &'static str,
    pub page_title: &'static str,
    pub quick_actions: &'static str,
    pub settings_heading: &'static str,
    pub language_title: &'static str,
    pub language_desc: &'static str,
    pub safe_mode_title: &'static str,
    pub safe_mode_desc: &'static str,
    pub dev_tools_title: &'static str,
    pub dev_tools_desc: &'static str,
    pub custom_themes_title: &'static str,
    pub custom_themes_desc: &'static str,
}

pub const SETTINGS_RU: SettingsStrings = SettingsStrings {
    section_title: "ONECORD",
    tab_onecord: "OneCord",
    tab_plugins: "Плагины",
    tab_themes: "Темы",
    tab_updater: "Обновления",
    tab_backup: "Резервная копия",
    page_title: "Настройки OneCord",
    quick_actions: "Быстрые действия",
    settings_heading: "Параметры",
    language_title: "Язык OneCord",
    language_desc: "Применяется к настройкам OneCord и установщику (Русский / English).",
    safe_mode_title: "Безопасный режим (без плагинов)",
    safe_mode_desc: "Требуется полный перезапуск Discord",
    dev_tools_title: "Инструменты разработчика",
    dev_tools_desc: "Требуется полный перезапуск Discord",
    custom_themes_title: "Локальные темы",
    custom_themes_desc: "Подключает темы из %APPDATA%\\OneCord\\themes (стандартная тема Discord не меняется)",
};

pub const SETTINGS_EN: SettingsStrings = SettingsStrings {
    section_title: "ONECORD",
    tab_onecord: "OneCord",
    tab_plugins: "Plugins",
    tab_themes: "Themes",
    tab_updater: "Updater",
    tab_backup: "Backup & Restore",
    page_title: "OneCord Settings",
    quick_actions: "Quick Actions",
    settings_heading: "Settings",
    language_title: "OneCord Language",
    language_desc: "Applies to OneCord settings and the installer (English / Русский).",
    safe_mode_title: "Safe Mode (No Plugins)",
    safe_mode_desc: "Requires a full restart",
    dev_tools_title: "Enable Developer Tools",
    dev_tools_desc: "Requires a full restart",
    custom_themes_title: "Local Themes",
    custom_themes_desc: "Loads themes from %APPDATA%\\OneCord\\themes (default Discord theme stays unchanged)",
};

impl SettingsStrings {
    pub const fn for_lang(lang: AppLanguage) -> &'static Self {
        match lang {
            AppLanguage::Ru => &SETTINGS_RU,
            AppLanguage::En => &SETTINGS_EN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_parsing_and_toggle_work() {
        assert_eq!(AppLanguage::parse("ru"), Some(AppLanguage::Ru));
        assert_eq!(AppLanguage::parse("EN"), Some(AppLanguage::En));
        assert_eq!(AppLanguage::parse("English"), Some(AppLanguage::En));
        assert_eq!(AppLanguage::parse("Русский"), Some(AppLanguage::Ru));
        assert_eq!(AppLanguage::parse("русский"), Some(AppLanguage::Ru));
        assert_eq!(AppLanguage::parse("fr"), None);
        assert_eq!(AppLanguage::Ru.toggle(), AppLanguage::En);
        assert_eq!(AppLanguage::En.toggle(), AppLanguage::Ru);
    }

    #[test]
    fn strings_exist_for_both_languages() {
        assert_eq!(InstallerStrings::for_lang(AppLanguage::Ru).btn_install, "Установить");
        assert_eq!(InstallerStrings::for_lang(AppLanguage::En).btn_install, "Install");
        assert_eq!(SettingsStrings::for_lang(AppLanguage::Ru).tab_plugins, "Плагины");
        assert_eq!(SettingsStrings::for_lang(AppLanguage::En).tab_plugins, "Plugins");
    }
}
