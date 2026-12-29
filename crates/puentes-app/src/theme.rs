//! Color tokens, type scale and widget styles. Every size and color in the app comes from here.
use iced::font::Weight;
use iced::theme::Palette as IcedPalette;
use iced::widget::{button, checkbox, container, pick_list, radio, scrollable, slider, text_input};
use iced::{Background, Border, Color, Font, Shadow, Theme, border};
use puentes_core::{SoilKind, TmdMode};

pub const SANS: Font = Font::with_name("IBM Plex Sans");
pub const MEDIUM: Font = Font {
    weight: Weight::Medium,
    ..SANS
};
pub const SEMIBOLD: Font = Font {
    weight: Weight::Semibold,
    ..SANS
};

/// The three body sizes. Only the wordmark and the main result step outside them.
pub const SMALL: f32 = 13.0;
pub const BODY: f32 = 15.0;
pub const HEADING: f32 = 20.0;
pub const WORDMARK: f32 = 24.0;
pub const RESULT: f32 = 48.0;

pub const RADIUS: f32 = 6.0;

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

    pub fn tokens(self) -> Tokens {
        match self {
            AppTheme::Light => Tokens {
                bg: hex(0xE9EDF0),
                stage: hex(0xF8FAFB),
                line: hex(0xCDD6DC),
                control: hex(0x748490),
                ink: hex(0x14212B),
                soft: hex(0x50616D),
                accent: hex(0xBF3418),
                on_accent: Color::WHITE,
                tmd: hex(0x1F6FA8),
                none: hex(0x5A6B77),
                rock: hex(0xB4BEC5),
                clay: hex(0xC9A893),
                sand: hex(0xDCCB9A),
            },
            AppTheme::Dark => Tokens {
                bg: hex(0x0F1A22),
                stage: hex(0x15232D),
                line: hex(0x2A3B47),
                control: hex(0x6E818E),
                ink: hex(0xE4EBEF),
                soft: hex(0x9BACB7),
                accent: hex(0xFF6A45),
                on_accent: hex(0x0F1A22),
                tmd: hex(0x5FB0E5),
                none: hex(0x8798A3),
                rock: hex(0x33434E),
                clay: hex(0x4A3A33),
                sand: hex(0x4A4431),
            },
        }
    }

    pub fn iced(self) -> Theme {
        let t = self.tokens();
        Theme::custom(
            "Puentes",
            IcedPalette {
                background: t.bg,
                text: t.ink,
                primary: t.accent,
                success: t.tmd,
                warning: t.accent,
                danger: t.accent,
            },
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Tokens {
    pub bg: Color,
    pub stage: Color,
    pub line: Color,
    /// Outlines of interactive controls, at least 3:1 against both surfaces.
    pub control: Color,
    pub ink: Color,
    pub soft: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub tmd: Color,
    pub none: Color,
    pub rock: Color,
    pub clay: Color,
    pub sand: Color,
}

impl Tokens {
    pub fn mode(self, mode: TmdMode) -> Color {
        match mode {
            TmdMode::None => self.none,
            TmdMode::Tmd => self.tmd,
            TmdMode::NsTmd => self.accent,
        }
    }

    pub fn soil(self, kind: SoilKind) -> Color {
        match kind {
            SoilKind::Rock => self.rock,
            SoilKind::Clay => self.clay,
            SoilKind::Sand => self.sand,
        }
    }
}

pub const fn hex(v: u32) -> Color {
    Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub fn alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

/// Blend from `a` to `b`.
pub fn mix(a: Color, b: Color, f: f32) -> Color {
    let m = |x: f32, y: f32| x + (y - x) * f;
    Color::from_rgb(m(a.r, b.r), m(a.g, b.g), m(a.b, b.b))
}

pub fn fill(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style::default().background(color)
}

fn flat(background: Option<Color>, text_color: Color, border: Border) -> button::Style {
    button::Style {
        background: background.map(Background::Color),
        text_color,
        border,
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn nav_button(t: Tokens, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let bg = match (active, hovered) {
            (true, _) => Some(t.stage),
            (false, true) => Some(alpha(t.stage, 0.55)),
            _ => None,
        };
        flat(
            bg,
            if active || hovered { t.ink } else { t.soft },
            border::rounded(RADIUS),
        )
    }
}

pub fn segment(t: Tokens, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let bg = active.then_some(t.ink);
        let text = match (active, hovered) {
            (true, _) => t.stage,
            (false, true) => t.ink,
            _ => t.soft,
        };
        flat(bg, text, border::rounded(RADIUS - 2.0))
    }
}

pub fn primary_button(t: Tokens) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, text) = match status {
            button::Status::Disabled => (t.line, t.soft),
            button::Status::Hovered | button::Status::Pressed => {
                (alpha(t.accent, 0.88), t.on_accent)
            }
            button::Status::Active => (t.accent, t.on_accent),
        };
        flat(Some(bg), text, border::rounded(RADIUS))
    }
}

pub fn quiet_button(t: Tokens) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        flat(
            hovered.then_some(alpha(t.line, 0.6)),
            if hovered { t.ink } else { t.soft },
            border::rounded(RADIUS),
        )
    }
}

/// Secondary action with a visible outline.
pub fn outline_button(t: Tokens) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, text, edge) = match status {
            button::Status::Disabled => (None, t.soft, t.line),
            button::Status::Hovered | button::Status::Pressed => (Some(t.bg), t.ink, t.ink),
            button::Status::Active => (None, t.ink, t.control),
        };
        flat(bg, text, border::rounded(RADIUS).color(edge).width(1))
    }
}

pub fn check_style(t: Tokens) -> impl Fn(&Theme, checkbox::Status) -> checkbox::Style {
    move |_, status| {
        let (checkbox::Status::Active { is_checked }
        | checkbox::Status::Hovered { is_checked }
        | checkbox::Status::Disabled { is_checked }) = status;
        checkbox::Style {
            background: if is_checked { t.ink } else { t.stage }.into(),
            icon_color: t.stage,
            border: border::rounded(4)
                .color(if is_checked { t.ink } else { t.control })
                .width(1),
            text_color: Some(t.ink),
        }
    }
}

/// Button without a surface, for disclosure rows.
pub fn text_button(t: Tokens) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        flat(
            None,
            if hovered { t.accent } else { t.ink },
            Border::default(),
        )
    }
}

pub fn slider_style(t: Tokens) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_, status| slider::Style {
        rail: slider::Rail {
            backgrounds: (t.ink.into(), t.line.into()),
            width: 3.0,
            border: border::rounded(2),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle {
                radius: if status == slider::Status::Active {
                    7.0
                } else {
                    8.0
                },
            },
            background: t.stage.into(),
            border_width: 2.0,
            border_color: if status == slider::Status::Dragged {
                t.accent
            } else {
                t.ink
            },
        },
    }
}

pub fn radio_style(t: Tokens, dot: Color) -> impl Fn(&Theme, radio::Status) -> radio::Style {
    move |_, status| {
        let (radio::Status::Active { is_selected } | radio::Status::Hovered { is_selected }) =
            status;
        radio::Style {
            background: t.stage.into(),
            dot_color: dot,
            border_width: if is_selected { 2.0 } else { 1.0 },
            border_color: if is_selected { dot } else { t.control },
            text_color: Some(t.ink),
        }
    }
}

/// `custom` drops the fill when the current values no longer match any option.
pub fn pick_style(
    t: Tokens,
    custom: bool,
) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
    move |_, status| pick_list::Style {
        text_color: t.ink,
        placeholder_color: t.soft,
        handle_color: t.soft,
        background: if custom { t.bg } else { t.stage }.into(),
        border: Border {
            color: if status == pick_list::Status::Active {
                t.control
            } else {
                t.ink
            },
            width: 1.0,
            radius: RADIUS.into(),
        },
    }
}

pub fn menu_style(t: Tokens) -> impl Fn(&Theme) -> iced::overlay::menu::Style {
    move |_| iced::overlay::menu::Style {
        background: t.stage.into(),
        border: Border {
            color: t.control,
            width: 1.0,
            radius: RADIUS.into(),
        },
        text_color: t.ink,
        selected_text_color: t.stage,
        selected_background: t.ink.into(),
        shadow: Shadow::default(),
    }
}

pub fn input_style(t: Tokens) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let focused = matches!(status, text_input::Status::Focused { .. });
        text_input::Style {
            background: t.stage.into(),
            border: Border {
                color: if focused { t.ink } else { t.control },
                width: 1.0,
                radius: RADIUS.into(),
            },
            icon: t.soft,
            placeholder: t.soft,
            value: t.ink,
            selection: alpha(t.accent, 0.3),
        }
    }
}

pub fn scroll_style(t: Tokens) -> impl Fn(&Theme, scrollable::Status) -> scrollable::Style {
    move |theme, status| {
        let mut s = scrollable::default(theme, status);
        for rail in [&mut s.vertical_rail, &mut s.horizontal_rail] {
            rail.background = None;
            rail.scroller.background = alpha(t.control, 0.6).into();
        }
        s.gap = None;
        s
    }
}
