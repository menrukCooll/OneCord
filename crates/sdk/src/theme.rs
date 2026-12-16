use serde::{Deserialize, Serialize};

/// Состояние ТОЛЬКО карточки-баннера OneCord (где находится гифка Niko).
/// Тема самого Discord НИКОГДА не меняется этими токенами.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum BannerStyleMode {
    #[default]
    Monochrome,
    OneShotPurple,
}

impl BannerStyleMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Monochrome => Self::OneShotPurple,
            Self::OneShotPurple => Self::Monochrome,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BannerTokens {
    pub bg_start: [u8; 3],
    pub bg_end: [u8; 3],
    pub border: [u8; 3],
    pub title_fg: [u8; 3],
    pub mascot_colored: bool,
}

impl BannerTokens {
    pub const fn resolve(mode: BannerStyleMode) -> Self {
        match mode {
            BannerStyleMode::Monochrome => Self {
                bg_start: [36, 36, 40],
                bg_end: [26, 26, 30],
                border: [64, 64, 70],
                title_fg: [248, 248, 250],
                mascot_colored: false,
            },
            BannerStyleMode::OneShotPurple => Self {
                bg_start: [88, 44, 152],
                bg_end: [54, 24, 98],
                border: [162, 108, 255],
                title_fg: [255, 255, 255],
                mascot_colored: true,
            },
        }
    }
}

/// Палитра ОТДЕЛЬНОГО окна OneCordInstaller.exe (GUI загрузки и обновления).
/// Всегда строгий чёрно-белый стиль.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallerMonochromePalette {
    pub bg_window: [u8; 3],
    pub bg_surface: [u8; 3],
    pub bg_button: [u8; 3],
    pub bg_button_hover: [u8; 3],
    pub border: [u8; 3],
    pub text_primary: [u8; 3],
    pub text_muted: [u8; 3],
    pub primary_btn_bg: [u8; 3],
    pub primary_btn_fg: [u8; 3],
}

pub const INSTALLER_PALETTE: InstallerMonochromePalette = InstallerMonochromePalette {
    bg_window: [16, 16, 18],
    bg_surface: [24, 24, 27],
    bg_button: [34, 34, 38],
    bg_button_hover: [48, 48, 54],
    border: [60, 60, 66],
    text_primary: [244, 244, 246],
    text_muted: [160, 160, 168],
    primary_btn_bg: [244, 244, 246],
    primary_btn_fg: [16, 16, 18],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_toggle_roundtrips() {
        let m = BannerStyleMode::default();
        assert!(!BannerTokens::resolve(m).mascot_colored);
        let p = m.toggle();
        assert!(BannerTokens::resolve(p).mascot_colored);
        assert_eq!(p.toggle(), BannerStyleMode::Monochrome);
    }
}
