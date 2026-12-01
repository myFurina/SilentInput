use iced::theme::{Base as ThemeBase, Palette};
use iced::{Color, Theme};

const fn hex(rgb: u32) -> Color {
    let r = ((rgb >> 16) & 0xFF) as f32 / 255.0;
    let g = ((rgb >> 8) & 0xFF) as f32 / 255.0;
    let b = (rgb & 0xFF) as f32 / 255.0;
    Color::from_rgb(r, g, b)
}

pub(super) fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::from_rgb(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightThemePreset {
    DefaultLight,
    LegacyLight,
    Catppuccin,
    Everforest,
    GruvboxMaterial,
    OneLight,
    SolarizedLight,
}

impl LightThemePreset {
    pub const ALL: &'static [Self] = &[
        Self::DefaultLight,
        Self::LegacyLight,
        Self::Catppuccin,
        Self::Everforest,
        Self::GruvboxMaterial,
        Self::OneLight,
        Self::SolarizedLight,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::DefaultLight => "default_light",
            Self::LegacyLight => "legacy_light",
            Self::Catppuccin => "catppuccin",
            Self::Everforest => "everforest",
            Self::GruvboxMaterial => "gruvbox_material",
            Self::OneLight => "one_light",
            Self::SolarizedLight => "solarized_light",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::DefaultLight => "Default Light",
            Self::LegacyLight => "Legacy Light",
            Self::Catppuccin => "Catppuccin",
            Self::Everforest => "Everforest",
            Self::GruvboxMaterial => "Gruvbox Material",
            Self::OneLight => "One Light",
            Self::SolarizedLight => "Solarized Light",
        }
    }

    pub const fn theme_name(self) -> &'static str {
        match self {
            Self::DefaultLight => "SilentInput:light:default_light",
            Self::LegacyLight => "SilentInput:light:legacy_light",
            Self::Catppuccin => "SilentInput:light:catppuccin",
            Self::Everforest => "SilentInput:light:everforest",
            Self::GruvboxMaterial => "SilentInput:light:gruvbox_material",
            Self::OneLight => "SilentInput:light:one_light",
            Self::SolarizedLight => "SilentInput:light:solarized_light",
        }
    }

    pub fn from_key(raw: &str) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|preset| preset.key() == raw)
            .unwrap_or(Self::DefaultLight)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DarkThemePreset {
    DefaultDark,
    LegacyDark,
    Catppuccin,
    Dracula,
    Everforest,
    GruvboxMaterial,
    Monokai,
    Nord,
    OneDarkPro,
    TokyoNight,
    SolarizedDark,
    Vesper,
}

impl DarkThemePreset {
    pub const ALL: &'static [Self] = &[
        Self::DefaultDark,
        Self::LegacyDark,
        Self::Catppuccin,
        Self::Dracula,
        Self::Everforest,
        Self::GruvboxMaterial,
        Self::Monokai,
        Self::Nord,
        Self::OneDarkPro,
        Self::TokyoNight,
        Self::SolarizedDark,
        Self::Vesper,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::DefaultDark => "default_dark",
            Self::LegacyDark => "legacy_dark",
            Self::Catppuccin => "catppuccin",
            Self::Dracula => "dracula",
            Self::Everforest => "everforest",
            Self::GruvboxMaterial => "gruvbox_material",
            Self::Monokai => "monokai",
            Self::Nord => "nord",
            Self::OneDarkPro => "one_dark_pro",
            Self::TokyoNight => "tokyo_night",
            Self::SolarizedDark => "solarized_dark",
            Self::Vesper => "vesper",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::DefaultDark => "Default Dark",
            Self::LegacyDark => "Legacy Dark",
            Self::Catppuccin => "Catppuccin",
            Self::Dracula => "Dracula",
            Self::Everforest => "Everforest",
            Self::GruvboxMaterial => "Gruvbox Material",
            Self::Monokai => "Monokai",
            Self::Nord => "Nord",
            Self::OneDarkPro => "One Dark Pro",
            Self::TokyoNight => "Tokyo Night",
            Self::SolarizedDark => "Solarized Dark",
            Self::Vesper => "Vesper",
        }
    }

    pub const fn theme_name(self) -> &'static str {
        match self {
            Self::DefaultDark => "SilentInput:dark:default_dark",
            Self::LegacyDark => "SilentInput:dark:legacy_dark",
            Self::Catppuccin => "SilentInput:dark:catppuccin",
            Self::Dracula => "SilentInput:dark:dracula",
            Self::Everforest => "SilentInput:dark:everforest",
            Self::GruvboxMaterial => "SilentInput:dark:gruvbox_material",
            Self::Monokai => "SilentInput:dark:monokai",
            Self::Nord => "SilentInput:dark:nord",
            Self::OneDarkPro => "SilentInput:dark:one_dark_pro",
            Self::TokyoNight => "SilentInput:dark:tokyo_night",
            Self::SolarizedDark => "SilentInput:dark:solarized_dark",
            Self::Vesper => "SilentInput:dark:vesper",
        }
    }

    pub fn from_key(raw: &str) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|preset| preset.key() == raw)
            .unwrap_or(Self::DefaultDark)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GuiPalette {
    pub is_dark: bool,
    pub canvas: Color,
    pub card: Color,
    pub subtle: Color,
    pub border: Color,
    pub text_primary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub accent_container: Color,
    pub on_accent_container: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub danger_bg: Color,
}

impl GuiPalette {
    pub fn preview_swatches(&self) -> [Color; 3] {
        [self.canvas, self.subtle, self.accent]
    }

    pub fn hover(&self) -> Color {
        if self.is_dark {
            mix(self.subtle, Color::WHITE, 0.07)
        } else {
            mix(self.subtle, Color::BLACK, 0.05)
        }
    }

    pub fn pressed(&self) -> Color {
        if self.is_dark {
            mix(self.subtle, Color::WHITE, 0.13)
        } else {
            mix(self.subtle, Color::BLACK, 0.10)
        }
    }

    pub fn accent_hover(&self) -> Color {
        if self.is_dark {
            mix(self.accent, Color::WHITE, 0.16)
        } else {
            mix(self.accent, Color::WHITE, 0.14)
        }
    }

    pub fn accent_pressed(&self) -> Color {
        mix(self.accent, self.canvas, 0.18)
    }

    pub fn success_bg(&self) -> Color {
        mix(self.card, self.success, if self.is_dark { 0.16 } else { 0.12 })
    }

    pub fn warning_bg(&self) -> Color {
        mix(self.card, self.warning, if self.is_dark { 0.16 } else { 0.13 })
    }

    pub fn warning_hover(&self) -> Color {
        mix(self.card, self.warning, if self.is_dark { 0.22 } else { 0.19 })
    }

    pub fn warning_pressed(&self) -> Color {
        mix(self.card, self.warning, if self.is_dark { 0.28 } else { 0.25 })
    }

    pub fn danger_hover(&self) -> Color {
        mix(self.danger_bg, self.danger, 0.16)
    }

    pub fn danger_pressed(&self) -> Color {
        mix(self.danger_bg, self.danger, 0.26)
    }
}

pub const fn light_palette(preset: LightThemePreset) -> GuiPalette {
    match preset {
        LightThemePreset::DefaultLight => GuiPalette {
            is_dark: false,
            canvas: hex(0xF4F5F7),
            card: hex(0xFFFFFF),
            subtle: hex(0xECEEF1),
            border: hex(0xD4D8E0),
            accent: hex(0x111318),
            on_accent: hex(0xFFFFFF),
            accent_container: hex(0xE2E5EC),
            on_accent_container: hex(0x111318),
            text_primary: hex(0x111318),
            text_muted: hex(0x5B6270),
            success: hex(0x15803D),
            warning: hex(0xC06905),
            danger: hex(0xD12727),
            danger_bg: hex(0xFEE2E2),
        },
        LightThemePreset::LegacyLight => GuiPalette {
            is_dark: false,
            canvas: hex(0xFAFAFA),
            card: hex(0xFFFFFF),
            subtle: hex(0xF0F0F0),
            border: hex(0xD4D4D4),
            accent: hex(0x000000),
            on_accent: hex(0xFFFFFF),
            accent_container: hex(0xE5E5E5),
            on_accent_container: hex(0x000000),
            text_primary: hex(0x000000),
            text_muted: hex(0x525252),
            success: hex(0x15803D),
            warning: hex(0xC06905),
            danger: hex(0x404040),
            danger_bg: hex(0xE5E5E5),
        },
        LightThemePreset::Catppuccin => GuiPalette {
            is_dark: false,
            canvas: hex(0xEFF1F5),
            card: hex(0xFFFFFF),
            subtle: hex(0xE6E9EF),
            border: hex(0xBCC0CC),
            accent: hex(0x8839EF),
            on_accent: hex(0xFFFFFF),
            accent_container: hex(0xE6DDF7),
            on_accent_container: hex(0x4C4F69),
            text_primary: hex(0x4C4F69),
            text_muted: hex(0x6C6F85),
            success: hex(0x40A02B),
            warning: hex(0xDF8E1D),
            danger: hex(0xD20F39),
            danger_bg: hex(0xF9D8E0),
        },
        LightThemePreset::Everforest => GuiPalette {
            is_dark: false,
            canvas: hex(0xF4F0D9),
            card: hex(0xFDF6E3),
            subtle: hex(0xE8E2C8),
            border: hex(0xD1C9AC),
            accent: hex(0x5C7E10),
            on_accent: hex(0xFDF6E3),
            accent_container: hex(0xDCE2C4),
            on_accent_container: hex(0x3C474D),
            text_primary: hex(0x5C6A72),
            text_muted: hex(0x7A8478),
            success: hex(0x5C7E10),
            warning: hex(0xDFA000),
            danger: hex(0xD85C60),
            danger_bg: hex(0xF6D9D5),
        },
        LightThemePreset::GruvboxMaterial => GuiPalette {
            is_dark: false,
            canvas: hex(0xF2E5BC),
            card: hex(0xFBF1C7),
            subtle: hex(0xEBDBB2),
            border: hex(0xD5C4A1),
            accent: hex(0xAF3A03),
            on_accent: hex(0xFBF1C7),
            accent_container: hex(0xE9CFA8),
            on_accent_container: hex(0x3C3836),
            text_primary: hex(0x3C3836),
            text_muted: hex(0x665C54),
            success: hex(0x427B58),
            warning: hex(0xB47109),
            danger: hex(0xC14A4A),
            danger_bg: hex(0xF2D0C8),
        },
        LightThemePreset::OneLight => GuiPalette {
            is_dark: false,
            canvas: hex(0xF4F4F6),
            card: hex(0xFFFFFF),
            subtle: hex(0xE9E9ED),
            border: hex(0xCFD1D8),
            accent: hex(0x4078F2),
            on_accent: hex(0xFFFFFF),
            accent_container: hex(0xDCE6FC),
            on_accent_container: hex(0x1E3A7A),
            text_primary: hex(0x383A42),
            text_muted: hex(0x696C77),
            success: hex(0x50A14F),
            warning: hex(0xC18401),
            danger: hex(0xE45649),
            danger_bg: hex(0xFADCD9),
        },
        LightThemePreset::SolarizedLight => GuiPalette {
            is_dark: false,
            canvas: hex(0xEEE8D5),
            card: hex(0xFDF6E3),
            subtle: hex(0xE6DFCB),
            border: hex(0xD3CBB5),
            accent: hex(0x268BD2),
            on_accent: hex(0xFDF6E3),
            accent_container: hex(0xD6E7F2),
            on_accent_container: hex(0x073642),
            text_primary: hex(0x073642),
            text_muted: hex(0x657B83),
            success: hex(0x859900),
            warning: hex(0xB58900),
            danger: hex(0xDC322F),
            danger_bg: hex(0xF5D5D0),
        },
    }
}

pub const fn dark_palette(preset: DarkThemePreset) -> GuiPalette {
    match preset {
        DarkThemePreset::DefaultDark => GuiPalette {
            is_dark: true,
            canvas: hex(0x0B0C0F),
            card: hex(0x15171D),
            subtle: hex(0x20232B),
            border: hex(0x2E3340),
            accent: hex(0xF3F4F6),
            on_accent: hex(0x0B0C0F),
            accent_container: hex(0x2A2F3A),
            on_accent_container: hex(0xF3F4F6),
            text_primary: hex(0xF3F4F6),
            text_muted: hex(0x9CA3AF),
            success: hex(0x22C55E),
            warning: hex(0xFBBF24),
            danger: hex(0xF87171),
            danger_bg: hex(0x3B1D22),
        },
        DarkThemePreset::LegacyDark => GuiPalette {
            is_dark: true,
            canvas: hex(0x000000),
            card: hex(0x121212),
            subtle: hex(0x1E1E1E),
            border: hex(0x333333),
            accent: hex(0xFFFFFF),
            on_accent: hex(0x000000),
            accent_container: hex(0x2C2C2C),
            on_accent_container: hex(0xFFFFFF),
            text_primary: hex(0xFFFFFF),
            text_muted: hex(0xA3A3A3),
            success: hex(0x22C55E),
            warning: hex(0xFBBF24),
            danger: hex(0xD4D4D4),
            danger_bg: hex(0x262626),
        },
        DarkThemePreset::Catppuccin => GuiPalette {
            is_dark: true,
            canvas: hex(0x181825),
            card: hex(0x1E1E2E),
            subtle: hex(0x313244),
            border: hex(0x45475A),
            accent: hex(0xCBA6F7),
            on_accent: hex(0x11111B),
            accent_container: hex(0x3B3452),
            on_accent_container: hex(0xCDD6F4),
            text_primary: hex(0xCDD6F4),
            text_muted: hex(0xA6ADC8),
            success: hex(0xA6E3A1),
            warning: hex(0xF9E2AF),
            danger: hex(0xF38BA8),
            danger_bg: hex(0x452534),
        },
        DarkThemePreset::Dracula => GuiPalette {
            is_dark: true,
            canvas: hex(0x1E1F29),
            card: hex(0x282A36),
            subtle: hex(0x343746),
            border: hex(0x44475A),
            accent: hex(0xBD93F9),
            on_accent: hex(0x191A21),
            accent_container: hex(0x3E3557),
            on_accent_container: hex(0xF8F8F2),
            text_primary: hex(0xF8F8F2),
            text_muted: hex(0xA4B0D6),
            success: hex(0x50FA7B),
            warning: hex(0xF1FA8C),
            danger: hex(0xFF5555),
            danger_bg: hex(0x4D232A),
        },
        DarkThemePreset::Everforest => GuiPalette {
            is_dark: true,
            canvas: hex(0x232A2E),
            card: hex(0x2D353B),
            subtle: hex(0x374145),
            border: hex(0x4F585E),
            accent: hex(0xA7C080),
            on_accent: hex(0x232A2E),
            accent_container: hex(0x3C4841),
            on_accent_container: hex(0xD3C6AA),
            text_primary: hex(0xD3C6AA),
            text_muted: hex(0x9DA9A0),
            success: hex(0xA7C080),
            warning: hex(0xDBBC7F),
            danger: hex(0xE67E80),
            danger_bg: hex(0x4C373A),
        },
        DarkThemePreset::GruvboxMaterial => GuiPalette {
            is_dark: true,
            canvas: hex(0x1D2021),
            card: hex(0x282828),
            subtle: hex(0x32302F),
            border: hex(0x504945),
            accent: hex(0xD8A657),
            on_accent: hex(0x1D2021),
            accent_container: hex(0x463A26),
            on_accent_container: hex(0xEBDBB2),
            text_primary: hex(0xD4BE98),
            text_muted: hex(0xA89984),
            success: hex(0xA9B665),
            warning: hex(0xD8A657),
            danger: hex(0xEA6962),
            danger_bg: hex(0x4C2927),
        },
        DarkThemePreset::Monokai => GuiPalette {
            is_dark: true,
            canvas: hex(0x1E1F1A),
            card: hex(0x272822),
            subtle: hex(0x36372F),
            border: hex(0x49483E),
            accent: hex(0xA6E22E),
            on_accent: hex(0x1E1F1A),
            accent_container: hex(0x3B4426),
            on_accent_container: hex(0xF8F8F2),
            text_primary: hex(0xF8F8F2),
            text_muted: hex(0xA5A394),
            success: hex(0xA6E22E),
            warning: hex(0xE6DB74),
            danger: hex(0xF92672),
            danger_bg: hex(0x4D1F32),
        },
        DarkThemePreset::Nord => GuiPalette {
            is_dark: true,
            canvas: hex(0x242933),
            card: hex(0x2E3440),
            subtle: hex(0x3B4252),
            border: hex(0x4C566A),
            accent: hex(0x88C0D0),
            on_accent: hex(0x1D222B),
            accent_container: hex(0x354957),
            on_accent_container: hex(0xECEFF4),
            text_primary: hex(0xECEFF4),
            text_muted: hex(0xAEB7C7),
            success: hex(0xA3BE8C),
            warning: hex(0xEBCB8B),
            danger: hex(0xBF616A),
            danger_bg: hex(0x462B31),
        },
        DarkThemePreset::OneDarkPro => GuiPalette {
            is_dark: true,
            canvas: hex(0x1E2127),
            card: hex(0x282C34),
            subtle: hex(0x333842),
            border: hex(0x434A57),
            accent: hex(0x61AFEF),
            on_accent: hex(0x181B20),
            accent_container: hex(0x2B3E52),
            on_accent_container: hex(0xE5E9F0),
            text_primary: hex(0xD7DAE0),
            text_muted: hex(0x8B93A3),
            success: hex(0x98C379),
            warning: hex(0xE5C07B),
            danger: hex(0xE06C75),
            danger_bg: hex(0x492B30),
        },
        DarkThemePreset::TokyoNight => GuiPalette {
            is_dark: true,
            canvas: hex(0x16161E),
            card: hex(0x1A1B26),
            subtle: hex(0x24283B),
            border: hex(0x3B4261),
            accent: hex(0x7AA2F7),
            on_accent: hex(0x15161E),
            accent_container: hex(0x283457),
            on_accent_container: hex(0xC0CAF5),
            text_primary: hex(0xC0CAF5),
            text_muted: hex(0x8B95C0),
            success: hex(0x9ECE6A),
            warning: hex(0xE0AF68),
            danger: hex(0xF7768E),
            danger_bg: hex(0x4A2433),
        },
        DarkThemePreset::SolarizedDark => GuiPalette {
            is_dark: true,
            canvas: hex(0x00212B),
            card: hex(0x002B36),
            subtle: hex(0x073642),
            border: hex(0x1A4E5C),
            accent: hex(0x2AA198),
            on_accent: hex(0x001F27),
            accent_container: hex(0x0B474D),
            on_accent_container: hex(0xEEE8D5),
            text_primary: hex(0xEEE8D5),
            text_muted: hex(0x93A1A1),
            success: hex(0x859900),
            warning: hex(0xB58900),
            danger: hex(0xDC322F),
            danger_bg: hex(0x492023),
        },
        DarkThemePreset::Vesper => GuiPalette {
            is_dark: true,
            canvas: hex(0x101010),
            card: hex(0x161616),
            subtle: hex(0x222222),
            border: hex(0x303030),
            accent: hex(0xFFC799),
            on_accent: hex(0x101010),
            accent_container: hex(0x332920),
            on_accent_container: hex(0xFFE4CC),
            text_primary: hex(0xFFFFFF),
            text_muted: hex(0xA0A0A0),
            success: hex(0x99FFE4),
            warning: hex(0xFFC799),
            danger: hex(0xFF8080),
            danger_bg: hex(0x3D1E1E),
        },
    }
}

pub fn palette_by_theme_name(name: &str) -> Option<GuiPalette> {
    if let Some(key) = name.strip_prefix("SilentInput:light:") {
        return LightThemePreset::ALL
            .iter()
            .copied()
            .find(|p| p.key() == key)
            .map(light_palette);
    }
    if let Some(key) = name.strip_prefix("SilentInput:dark:") {
        return DarkThemePreset::ALL
            .iter()
            .copied()
            .find(|p| p.key() == key)
            .map(dark_palette);
    }
    None
}

pub fn is_dark_theme(theme: &Theme) -> bool {
    let bg = theme.palette().background;
    (0.299 * bg.r + 0.587 * bg.g + 0.114 * bg.b) < 0.5
}

pub fn palette_from_theme(theme: &Theme) -> GuiPalette {
    if let Some(found) = palette_by_theme_name(ThemeBase::name(theme)) {
        return found;
    }
    if is_dark_theme(theme) {
        dark_palette(DarkThemePreset::DefaultDark)
    } else {
        light_palette(LightThemePreset::DefaultLight)
    }
}

pub fn build_theme(
    dark: bool,
    light_preset: LightThemePreset,
    dark_preset: DarkThemePreset,
) -> Theme {
    let (name, p) = if dark {
        (dark_preset.theme_name(), dark_palette(dark_preset))
    } else {
        (light_preset.theme_name(), light_palette(light_preset))
    };

    Theme::custom(
        name,
        Palette {
            background: p.canvas,
            text: p.text_primary,
            primary: p.accent,
            success: p.success,
            warning: p.warning,
            danger: p.danger,
        },
    )
}

