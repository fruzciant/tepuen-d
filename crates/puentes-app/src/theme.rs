use iced::theme::Palette as IcedPalette;
use iced::widget::{button, checkbox, container, scrollable, slider, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector};
use puentes_core::{SoilKind, TmdMode};

/// Switchable light (technical paper/CAD) and dark (sober lab instrument) themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTheme {
    Light,
    Dark,
}

impl AppTheme {
    pub fn toggle(self) -> Self {
        match self {
            AppTheme::Light => AppTheme::Dark,
            AppTheme::Dark => AppTheme::Light,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AppTheme::Light => "Claro",
            AppTheme::Dark => "Oscuro",
        }
    }

    pub fn palette(self) -> UiPalette {
        match self {
            AppTheme::Light => UiPalette {
                is_dark: false,
                bg: rgb(0xF4, 0xF6, 0xF8),
                sidebar: rgb(0xEB, 0xEF, 0xF4),
                surface: rgb(0xFF, 0xFF, 0xFF),
                surface_alt: rgb(0xF8, 0xFA, 0xFC),
                canvas_bg: rgb(0xFC, 0xFD, 0xFE),
                border: rgb(0xD5, 0xDC, 0xE5),
                border_strong: rgb(0x9A, 0xA8, 0xB8),
                grid: rgb(0xE6, 0xEC, 0xF2),
                ink: rgb(0x11, 0x18, 0x27),
                ink_muted: rgb(0x47, 0x55, 0x69),
                ink_dim: rgb(0x64, 0x74, 0x8B),
                structure: rgb(0x1D, 0x4E, 0xD8),
                seismic: rgb(0xC2, 0x41, 0x0C),
                ok: rgb(0x04, 0x78, 0x57),
                tmd: rgb(0xB4, 0x53, 0x09),
                nstmd: rgb(0xB9, 0x1C, 0x1C),
                rayleigh: rgb(0x6D, 0x28, 0xD9),
                soil_rock: rgb(0x47, 0x55, 0x69),
                soil_clay: rgb(0xC2, 0x41, 0x0C),
                soil_sand: rgb(0xA1, 0x62, 0x07),
                sky_top: rgb(0xE8, 0xF0, 0xF8),
                sky_bottom: rgb(0xF7, 0xFA, 0xFC),
            },
            AppTheme::Dark => UiPalette {
                is_dark: true,
                bg: rgb(0x0E, 0x11, 0x16),
                sidebar: rgb(0x12, 0x16, 0x1D),
                surface: rgb(0x16, 0x1B, 0x22),
                surface_alt: rgb(0x1B, 0x22, 0x2C),
                canvas_bg: rgb(0x0D, 0x11, 0x17),
                border: rgb(0x28, 0x32, 0x40),
                border_strong: rgb(0x47, 0x55, 0x69),
                grid: rgb(0x1D, 0x26, 0x33),
                ink: rgb(0xE6, 0xED, 0xF3),
                ink_muted: rgb(0x9C, 0xA7, 0xB5),
                ink_dim: rgb(0x73, 0x80, 0x91),
                structure: rgb(0x58, 0xA6, 0xFF),
                seismic: rgb(0xF0, 0x88, 0x3E),
                ok: rgb(0x3F, 0xB9, 0x50),
                tmd: rgb(0xD2, 0x99, 0x22),
                nstmd: rgb(0xF8, 0x51, 0x49),
                rayleigh: rgb(0xA3, 0x71, 0xF7),
                soil_rock: rgb(0x94, 0xA3, 0xB8),
                soil_clay: rgb(0xFB, 0x92, 0x3C),
                soil_sand: rgb(0xEA, 0xB3, 0x08),
                sky_top: rgb(0x0B, 0x10, 0x17),
                sky_bottom: rgb(0x13, 0x1B, 0x26),
            },
        }
    }

    pub fn to_iced_theme(self) -> Theme {
        let p = self.palette();
        Theme::custom(
            match self {
                AppTheme::Light => "Puentes Claro",
                AppTheme::Dark => "Puentes Oscuro",
            }
            .to_string(),
            IcedPalette {
                background: p.bg,
                text: p.ink,
                primary: p.structure,
                success: p.ok,
                warning: p.tmd,
                danger: p.nstmd,
            },
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct UiPalette {
    pub is_dark: bool,
    pub bg: Color,
    pub sidebar: Color,
    pub surface: Color,
    pub surface_alt: Color,
    pub canvas_bg: Color,
    pub border: Color,
    pub border_strong: Color,
    pub grid: Color,
    pub ink: Color,
    pub ink_muted: Color,
    pub ink_dim: Color,
    pub structure: Color,
    pub seismic: Color,
    pub ok: Color,
    pub tmd: Color,
    pub nstmd: Color,
    pub rayleigh: Color,
    pub soil_rock: Color,
    pub soil_clay: Color,
    pub soil_sand: Color,
    pub sky_top: Color,
    pub sky_bottom: Color,
}

impl UiPalette {
    pub fn mode_color(self, mode: TmdMode) -> Color {
        match mode {
            TmdMode::None => self.ink_muted,
            TmdMode::Tmd => self.tmd,
            TmdMode::NsTmd => self.nstmd,
        }
    }

    pub fn soil_color(self, kind: SoilKind) -> Color {
        match kind {
            SoilKind::Rock => self.soil_rock,
            SoilKind::Clay => self.soil_clay,
            SoilKind::Sand => self.soil_sand,
        }
    }
}

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

// ── Container styles ──────────────────────────────────────────────────────────

pub fn card_style(p: UiPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.surface)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 6.0.into(),
        },
        text_color: Some(p.ink),
        shadow: if p.is_dark {
            Shadow::default()
        } else {
            Shadow {
                color: Color::from_rgba(0.06, 0.09, 0.16, 0.04),
                offset: Vector::new(0.0, 1.0),
                blur_radius: 3.0,
            }
        },
        snap: true,
    }
}

pub fn subpanel_style(p: UiPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.surface_alt)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 5.0.into(),
        },
        text_color: Some(p.ink),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn accent_box_style(p: UiPalette, accent: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(with_alpha(
            accent,
            if p.is_dark { 0.11 } else { 0.07 },
        ))),
        border: Border {
            color: with_alpha(accent, if p.is_dark { 0.45 } else { 0.35 }),
            width: 1.0,
            radius: 5.0.into(),
        },
        text_color: Some(p.ink),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn sidebar_style(p: UiPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.sidebar)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(p.ink),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn topbar_style(p: UiPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.surface)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(p.ink),
        shadow: Shadow::default(),
        snap: true,
    }
}

// ── Button styles ─────────────────────────────────────────────────────────────

pub fn tab_button_style(p: UiPalette, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let hovered = matches!(status, button::Status::Hovered);
        let bg = if active {
            with_alpha(p.structure, if p.is_dark { 0.18 } else { 0.10 })
        } else if hovered {
            p.surface_alt
        } else {
            Color::TRANSPARENT
        };
        let border_col = if active {
            with_alpha(p.structure, 0.55)
        } else if hovered {
            p.border
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { p.structure } else { p.ink_muted },
            border: Border {
                color: border_col,
                width: 1.0,
                radius: 5.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn pill_button_style(
    p: UiPalette,
    active: bool,
    accent: Color,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let hovered = matches!(status, button::Status::Hovered);
        let disabled = matches!(status, button::Status::Disabled);
        let bg = if disabled {
            p.surface_alt
        } else if active {
            with_alpha(accent, if p.is_dark { 0.20 } else { 0.11 })
        } else if hovered {
            p.surface_alt
        } else {
            p.surface
        };
        let border_col = if disabled {
            p.border
        } else if active {
            accent
        } else if hovered {
            p.border_strong
        } else {
            p.border
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if disabled {
                p.ink_dim
            } else if active {
                accent
            } else {
                p.ink
            },
            border: Border {
                color: border_col,
                width: if active { 1.5 } else { 1.0 },
                radius: 5.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn primary_button_style(
    p: UiPalette,
    accent: Color,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let disabled = matches!(status, button::Status::Disabled);
        let hovered = matches!(status, button::Status::Hovered);
        let bg = if disabled {
            p.surface_alt
        } else if hovered {
            with_alpha(accent, 0.88)
        } else {
            accent
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if disabled { p.ink_dim } else { Color::WHITE },
            border: Border {
                color: if disabled { p.border } else { accent },
                width: 1.0,
                radius: 5.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn slider_style(p: UiPalette, accent: Color) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_theme, status| {
        let active = matches!(status, slider::Status::Hovered | slider::Status::Dragged);
        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(accent),
                    Background::Color(p.border),
                ),
                width: 3.5,
                border: Border {
                    radius: 2.0.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: if active { 6.5 } else { 5.5 },
                },
                background: Background::Color(p.surface),
                border_width: 2.0,
                border_color: accent,
            },
        }
    }
}

pub fn input_style(p: UiPalette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_theme, status| {
        let focused = matches!(status, text_input::Status::Focused { .. });
        text_input::Style {
            background: Background::Color(p.surface),
            border: Border {
                color: if focused { p.structure } else { p.border },
                width: 1.0,
                radius: 5.0.into(),
            },
            icon: p.ink_muted,
            placeholder: p.ink_dim,
            value: p.ink,
            selection: with_alpha(p.structure, 0.25),
        }
    }
}

pub fn checkbox_style(
    p: UiPalette,
    accent: Color,
) -> impl Fn(&Theme, checkbox::Status) -> checkbox::Style {
    move |_theme, status| {
        let checked = matches!(
            status,
            checkbox::Status::Active { is_checked: true }
                | checkbox::Status::Hovered { is_checked: true }
        );
        checkbox::Style {
            background: Background::Color(if checked { accent } else { p.surface }),
            icon_color: Color::WHITE,
            border: Border {
                radius: 3.0.into(),
                width: 1.0,
                color: if checked { accent } else { p.border_strong },
            },
            text_color: Some(p.ink),
        }
    }
}

pub fn subtle_scroll_style(
    p: UiPalette,
) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |theme, status| {
        let mut s = scrollable::default(theme, status);
        s.vertical_rail.scroller.background = Background::Color(p.border_strong);
        s.vertical_rail.background = Some(Background::Color(Color::TRANSPARENT));
        s
    }
}
