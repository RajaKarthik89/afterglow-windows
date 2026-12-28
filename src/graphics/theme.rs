use crate::graphics::album_artwork::ArtworkPalette;
use crate::utils::color::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AppThemeID {
    WarmPaper,
    Midnight,
    Slate,
    Nordic,
    Ember,
    Artwork,
}

impl AppThemeID {
    pub const ALL: [Self; 6] = [
        Self::WarmPaper,
        Self::Midnight,
        Self::Slate,
        Self::Nordic,
        Self::Ember,
        Self::Artwork,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::WarmPaper => "Warm Paper",
            Self::Midnight => "Midnight",
            Self::Slate => "Slate Studio",
            Self::Nordic => "Nordic Mist",
            Self::Ember => "Sunset Ember",
            Self::Artwork => "Match Artwork",
        }
    }

    pub fn is_dark(self) -> bool {
        !matches!(self, Self::WarmPaper)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StudioThemeTokens {
    pub id: AppThemeID,
    pub window_bg: Color,
    pub chrome_bg: Color,
    pub panel_bg: Color,
    pub card_bg: Color,
    pub border: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub stage_bg: Color,
    pub stage_text: Color,
    pub stage_secondary: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub is_dark: bool,
}

impl StudioThemeTokens {
    pub fn resolve(id: AppThemeID, artwork: Option<&ArtworkPalette>) -> Self {
        match id {
            AppThemeID::WarmPaper => Self {
                id,
                window_bg: Color::rgb(0.955, 0.945, 0.922),
                chrome_bg: Color::rgb(0.975, 0.968, 0.950),
                panel_bg: Color::rgb(0.940, 0.929, 0.904),
                card_bg: Color::rgb(0.985, 0.980, 0.968),
                border: Color::rgba(0.24, 0.21, 0.16, 0.12),
                text_primary: Color::rgb(0.11, 0.10, 0.088),
                text_secondary: Color::rgb(0.42, 0.39, 0.34),
                stage_bg: Color::rgb(0.082, 0.078, 0.070),
                stage_text: Color::rgb(0.960, 0.940, 0.885),
                stage_secondary: Color::rgb(0.660, 0.628, 0.560),
                accent: Color::rgb(0.76, 0.54, 0.24),
                accent_soft: Color::rgba(0.76, 0.54, 0.24, 0.16),
                is_dark: false,
            },
            AppThemeID::Midnight => Self {
                id,
                window_bg: Color::rgb(0.055, 0.060, 0.078),
                chrome_bg: Color::rgb(0.072, 0.078, 0.100),
                panel_bg: Color::rgb(0.064, 0.070, 0.090),
                card_bg: Color::rgb(0.102, 0.110, 0.138),
                border: Color::rgba(1.0, 1.0, 1.0, 0.09),
                text_primary: Color::rgb(0.94, 0.95, 0.98),
                text_secondary: Color::rgb(0.62, 0.66, 0.74),
                stage_bg: Color::rgb(0.036, 0.040, 0.058),
                stage_text: Color::rgb(0.96, 0.97, 1.0),
                stage_secondary: Color::rgb(0.58, 0.64, 0.78),
                accent: Color::rgb(0.52, 0.68, 0.98),
                accent_soft: Color::rgba(0.52, 0.68, 0.98, 0.18),
                is_dark: true,
            },
            AppThemeID::Slate => Self {
                id,
                window_bg: Color::rgb(0.090, 0.096, 0.106),
                chrome_bg: Color::rgb(0.110, 0.118, 0.130),
                panel_bg: Color::rgb(0.100, 0.108, 0.120),
                card_bg: Color::rgb(0.142, 0.152, 0.168),
                border: Color::rgba(1.0, 1.0, 1.0, 0.085),
                text_primary: Color::rgb(0.93, 0.94, 0.95),
                text_secondary: Color::rgb(0.62, 0.65, 0.69),
                stage_bg: Color::rgb(0.062, 0.068, 0.076),
                stage_text: Color::rgb(0.95, 0.95, 0.94),
                stage_secondary: Color::rgb(0.60, 0.64, 0.68),
                accent: Color::rgb(0.36, 0.78, 0.72),
                accent_soft: Color::rgba(0.36, 0.78, 0.72, 0.18),
                is_dark: true,
            },
            AppThemeID::Nordic => Self {
                id,
                window_bg: Color::rgb(0.078, 0.095, 0.118),
                chrome_bg: Color::rgb(0.096, 0.116, 0.142),
                panel_bg: Color::rgb(0.086, 0.104, 0.130),
                card_bg: Color::rgb(0.122, 0.146, 0.178),
                border: Color::rgba(0.84, 0.92, 1.0, 0.10),
                text_primary: Color::rgb(0.90, 0.94, 0.97),
                text_secondary: Color::rgb(0.58, 0.68, 0.76),
                stage_bg: Color::rgb(0.052, 0.068, 0.088),
                stage_text: Color::rgb(0.92, 0.96, 0.98),
                stage_secondary: Color::rgb(0.56, 0.68, 0.76),
                accent: Color::rgb(0.52, 0.80, 0.90),
                accent_soft: Color::rgba(0.52, 0.80, 0.90, 0.18),
                is_dark: true,
            },
            AppThemeID::Ember => Self {
                id,
                window_bg: Color::rgb(0.088, 0.062, 0.058),
                chrome_bg: Color::rgb(0.108, 0.076, 0.070),
                panel_bg: Color::rgb(0.098, 0.070, 0.064),
                card_bg: Color::rgb(0.142, 0.102, 0.092),
                border: Color::rgba(1.0, 0.86, 0.78, 0.10),
                text_primary: Color::rgb(0.97, 0.93, 0.89),
                text_secondary: Color::rgb(0.74, 0.62, 0.56),
                stage_bg: Color::rgb(0.058, 0.038, 0.034),
                stage_text: Color::rgb(0.98, 0.94, 0.88),
                stage_secondary: Color::rgb(0.76, 0.60, 0.52),
                accent: Color::rgb(0.96, 0.52, 0.30),
                accent_soft: Color::rgba(0.96, 0.52, 0.30, 0.18),
                is_dark: true,
            },
            AppThemeID::Artwork => {
                let pal = artwork.copied().unwrap_or_else(ArtworkPalette::default_studio);
                Self {
                    id,
                    window_bg: pal.surface,
                    chrome_bg: pal.surface.blend(Color::WHITE, 0.04),
                    panel_bg: pal.surface.blend(Color::BLACK, 0.14),
                    card_bg: pal.surface.blend(pal.primary, 0.10),
                    border: Color::rgba(1.0, 1.0, 1.0, 0.10),
                    text_primary: Color::rgb(0.96, 0.96, 0.97),
                    text_secondary: pal.secondary.blend(Color::WHITE, 0.38),
                    stage_bg: pal.deep,
                    stage_text: Color::rgb(0.98, 0.97, 0.95),
                    stage_secondary: pal.secondary.blend(Color::WHITE, 0.30),
                    accent: pal.primary,
                    accent_soft: pal.primary.with_opacity(0.20),
                    is_dark: true,
                }
            }
        }
    }
}
