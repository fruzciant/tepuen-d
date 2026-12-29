use iced::widget::{button, column, container, row, rule, slider, space, text};
use iced::{Alignment, Color, Element, Fill, Font, Length, Padding};

use crate::theme::{
    UiPalette, accent_box_style, card_style, pill_button_style, slider_style, with_alpha,
};

pub const MONO: Font = Font::MONOSPACE;

pub const ZOOM_STEPS: [f64; 9] = [0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0];

pub fn card<'a, M: 'a>(p: UiPalette, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    container(content)
        .padding(14)
        .width(Fill)
        .style(move |_| card_style(p))
        .into()
}

pub fn section_heading<'a, M: 'a>(p: UiPalette, title: &'a str) -> Element<'a, M> {
    text(title)
        .size(11)
        .font(MONO)
        .color(p.ink_muted)
        .into()
}

pub fn panel_title<'a, M: 'a>(
    p: UiPalette,
    title: &'a str,
    subtitle: Option<String>,
) -> Element<'a, M> {
    let mut col = column![text(title).size(14).color(p.ink)].spacing(2);
    if let Some(sub) = subtitle {
        col = col.push(text(sub).size(11).color(p.ink_muted));
    }
    col.into()
}

pub fn badge<'a, M: 'a>(p: UiPalette, label: impl Into<String>, accent: Color) -> Element<'a, M> {
    container(text(label.into()).size(11).font(MONO).color(accent))
        .padding(Padding::from([3, 8]))
        .style(move |_| accent_box_style(p, accent))
        .into()
}

pub fn divider<'a, M: 'a>(p: UiPalette) -> Element<'a, M> {
    rule::horizontal(1)
        .style(move |_| rule::Style {
            color: p.border,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        })
        .into()
}

/// Engineering parameter slider with symbol, label, tabular monospace readout, and bounds.
#[allow(clippy::too_many_arguments)]
pub fn param_slider<'a, M: 'a + Clone>(
    p: UiPalette,
    sym: &'a str,
    label: &'a str,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    display_val: String,
    unit: &'a str,
    accent: Color,
    on_change: impl Fn(f64) -> M + 'a,
) -> Element<'a, M> {
    let readout = if unit.is_empty() {
        display_val
    } else {
        format!("{display_val} {unit}")
    };

    let header = row![
        text(sym).size(12).font(MONO).color(accent),
        text(label).size(12).color(p.ink),
        space::horizontal(),
        container(text(readout).size(11).font(MONO).color(accent))
            .padding(Padding::from([2, 6]))
            .style(move |_| container::Style {
                background: Some(iced::Background::Color(with_alpha(
                    accent,
                    if p.is_dark { 0.14 } else { 0.09 },
                ))),
                border: iced::Border {
                    color: with_alpha(accent, 0.3),
                    width: 1.0,
                    radius: 4.0.into(),
                },
                ..Default::default()
            }),
    ]
    .spacing(5)
    .align_y(Alignment::Center);

    let sl = slider(min..=max, value, on_change)
        .step(step)
        .width(Fill)
        .style(slider_style(p, accent));

    column![header, sl].spacing(4).into()
}

pub fn metric_row<'a, M: 'a>(
    p: UiPalette,
    sym: &'a str,
    label: &'a str,
    value: String,
    unit: &'a str,
    accent: Color,
) -> Element<'a, M> {
    row![
        text(sym).size(11).font(MONO).color(accent).width(Length::Fixed(28.0)),
        text(label).size(11).color(p.ink_muted),
        space::horizontal(),
        text(value).size(12).font(MONO).color(p.ink),
        text(unit).size(10).font(MONO).color(p.ink_dim),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .into()
}

pub fn stat_tile<'a, M: 'a>(
    p: UiPalette,
    label: &'a str,
    value: String,
    unit: impl Into<String>,
    accent: Color,
) -> Element<'a, M> {
    let unit_s = unit.into();
    container(
        column![
            text(label).size(10).color(p.ink_muted),
            row![
                text(value).size(15).font(MONO).color(accent),
                text(unit_s).size(10).font(MONO).color(p.ink_dim),
            ]
            .spacing(4)
            .align_y(Alignment::End),
        ]
        .spacing(3),
    )
    .padding(Padding::from([8, 10]))
    .width(Fill)
    .style(move |_| crate::theme::subpanel_style(p))
    .into()
}

pub fn zoom_bar<'a, M: 'a + Clone>(
    p: UiPalette,
    label: &'a str,
    current: f64,
    accent: Color,
    on_select: impl Fn(f64) -> M + 'a,
) -> Element<'a, M> {
    let mut r = row![text(label).size(10).font(MONO).color(p.ink_muted)]
        .spacing(4)
        .align_y(Alignment::Center);

    for z in ZOOM_STEPS {
        let txt = if z < 1.0 {
            format!("1/{}×", (1.0 / z).round() as i32)
        } else if (z - 1.0).abs() < 1e-6 {
            "1×".to_string()
        } else {
            format!("{}×", z as i32)
        };
        let active = (current - z).abs() < 1e-6;
        r = r.push(
            button(text(txt).size(10).font(MONO))
                .padding(Padding::from([3, 7]))
                .style(pill_button_style(p, active, accent))
                .on_press(on_select(z)),
        );
    }

    r.into()
}

pub fn fmt_disp(v: f64) -> String {
    let a = v.abs();
    if a >= 0.01 {
        format!("{:.2} cm", a * 100.0)
    } else if a >= 1e-5 {
        format!("{:.3} mm", a * 1000.0)
    } else {
        format!("{a:.2e} m")
    }
}
