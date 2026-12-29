use iced::widget::{canvas, column, container, row, scrollable, text};
use iced::{Center, Color, Element, Fill, FillPortion, Shrink};
use puentes_core::{EARTH_LAYERS, calc_body_waves, calc_layer_params, magnitude_to_amplitude};

use crate::canvas::chart::{Curve, Phase};
use crate::canvas::earth::EarthSection;
use crate::canvas::particles::{Motion, Particles};
use crate::theme::{self, BODY, HEADING, MEDIUM, SEMIBOLD, SMALL};
use crate::widgets::{distance, divider, fact, length, num, sci, segmented};
use crate::{App, Message};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Particles,
    Speed,
    Period,
    Phase,
    Layers,
}

impl Tab {
    /// Whether the panel moves with time.
    pub fn moves(self) -> bool {
        matches!(self, Tab::Particles | Tab::Phase)
    }
}

/// Wavelengths of the P wave that fit in the width of the panel.
const P_WAVES: f64 = 3.0;

pub fn view(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let panel = match app.tab {
        Tab::Particles => particles(app),
        Tab::Speed => speed(app),
        Tab::Period => period(app),
        Tab::Phase => phase(app),
        Tab::Layers => layers(app),
    };
    column![
        header(app),
        canvas(EarthSection {
            tokens: t,
            selected: app.layer,
            cache: &app.earth_cache,
        })
        .width(Fill)
        .height(FillPortion(5)),
        column![
            segmented(
                t,
                &[
                    (Tab::Particles, "Ondas P y S"),
                    (Tab::Speed, "Velocidad"),
                    (Tab::Period, "Período"),
                    (Tab::Phase, "Fase"),
                    (Tab::Layers, "Todas las capas"),
                ],
                app.tab,
                Shrink,
                Message::SetTab,
            ),
            panel,
        ]
        .spacing(12)
        .padding([14, 24])
        .height(FillPortion(6)),
        divider(t),
    ]
    .into()
}

fn header(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let layer = &EARTH_LAYERS[app.layer];
    let (from, to) = layer.depth_km;
    let place = if layer.is_atmosphere() {
        "Sobre la superficie".to_string()
    } else {
        format!("De {from} a {to} km")
    };
    column![
        text(layer.name).size(HEADING).font(SEMIBOLD),
        column![
            text(format!("{place}, {}. {}.", layer.temp, layer.state))
                .size(BODY)
                .color(t.soft),
            text(layer.wave_note).size(BODY).color(t.soft),
        ]
        .spacing(2),
    ]
    .spacing(4)
    .padding([16, 24])
    .into()
}

fn particles(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let layer = &EARTH_LAYERS[app.layer];
    let v_p = layer.v_p_kms * 1e3;
    // Both strips cover the same distance, so the shorter S wave is seen as shorter.
    let width_m = P_WAVES * v_p / app.f0;
    let strip = |name: &'static str, what: &'static str, v: Option<f64>, motion| {
        let head = row![
            text(name).size(BODY).font(MEDIUM),
            text(what).size(SMALL).color(t.soft).width(Fill),
            text(v.map_or(String::new(), |v| format!(
                "{} km/s, longitud {}",
                num(v / 1e3, 2).trim_end_matches('0').trim_end_matches(','),
                distance(v / app.f0)
            )))
            .size(SMALL)
            .font(MEDIUM),
        ]
        .spacing(10)
        .align_y(Center);
        let body: Element<'_, Message> = match v {
            Some(v) => canvas(Particles {
                tokens: t,
                motion,
                waves: (width_m * app.f0 / v) as f32,
                amplitude: 13.0,
                cycles: app.cycles(),
                ground: t.bg,
                width_m,
            })
            .width(Fill)
            .height(Fill)
            .into(),
            None => container(
                text(if layer.is_atmosphere() {
                    "El aire no resiste el corte, así que esta onda no existe aquí."
                } else {
                    "El líquido no resiste el corte, así que esta onda no pasa."
                })
                .size(BODY)
                .color(t.soft),
            )
            .center(Fill)
            .style(theme::fill(t.bg))
            .into(),
        };
        column![head, body].spacing(6)
    };
    column![
        strip(
            "Onda P",
            "Empuja en la dirección en que avanza",
            Some(v_p),
            Motion::Push
        ),
        strip(
            "Onda S",
            "Sacude de lado a lado",
            layer.v_s_kms.map(|v| v * 1e3),
            Motion::Shear
        ),
    ]
    .spacing(12)
    .into()
}

fn with_facts<'a>(
    chart: Element<'a, Message>,
    facts: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![
        container(chart).width(Fill).height(Fill),
        scrollable(column(facts).spacing(10)).width(230),
    ]
    .spacing(28)
    .into()
}

fn speed(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let g = app.g_gpa * 1e9;
    let p = calc_body_waves(app.rho, g, app.f0, magnitude_to_amplitude(app.mw));
    let energy = |v| format!("{} J/m³", sci(v));
    let chart = canvas(Curve {
        tokens: t,
        f: Box::new(move |rho| (g / rho).sqrt() / 1e3),
        x_range: (1000.0, 5000.0),
        y_max: (g / 1000.0).sqrt() / 1e3 * 1.05,
        x_ticks: vec![1000.0, 2000.0, 3000.0, 4000.0, 5000.0],
        x_name: "Densidad (kg/m³)",
        y_name: "Velocidad de la onda S (km/s)",
        y_decimals: 1,
        at: app.rho,
        value: format!("{} km/s", num(p.v / 1e3, 2)),
    })
    .width(Fill)
    .height(Fill);
    with_facts(
        chart.into(),
        vec![
            fact(t, "Longitud de onda", distance(p.lambda)),
            fact(t, "Energía cinética", energy(p.ec)),
            fact(t, "Energía potencial", energy(p.ep)),
            fact(t, "Energía total", energy(p.em)),
            fact(t, "Intensidad", format!("{} W/m²", sci(p.intensity))),
            text("Es un medio aparte, con la densidad y la rigidez que elijas. No cambia con la capa.")
                .size(SMALL)
                .color(t.soft)
                .into(),
        ],
    )
}

fn period(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let chart = canvas(Curve {
        tokens: t,
        f: Box::new(|f| 1.0 / f),
        x_range: (0.5, 20.0),
        y_max: 2.1,
        x_ticks: vec![1.0, 5.0, 10.0, 15.0, 20.0],
        x_name: "Frecuencia (Hz)",
        y_name: "Período (s)",
        y_decimals: 1,
        at: app.f0,
        value: format!("{} s", num(1.0 / app.f0, 3)),
    })
    .width(Fill)
    .height(Fill);
    with_facts(
        chart.into(),
        vec![
            fact(t, "Frecuencia", format!("{} Hz", num(app.f0, 1))),
            fact(
                t,
                "Frecuencia angular",
                format!("{} rad/s", num(std::f64::consts::TAU * app.f0, 1)),
            ),
        ],
    )
}

fn phase(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let a = magnitude_to_amplitude(app.mw);
    let w = std::f64::consts::TAU * app.f0;
    let chart = canvas(Phase {
        tokens: t,
        cycles: app.cycles(),
    })
    .width(Fill)
    .height(Fill);
    with_facts(
        chart.into(),
        vec![
            fact(t, "Desplazamiento máx.", length(a)),
            fact(t, "Velocidad máx.", format!("{}/s", length(a * w))),
            fact(t, "Aceleración máx.", format!("{}/s²", length(a * w * w))),
            text("Una partícula del suelo va más rápido al pasar por el centro y se detiene en los extremos.")
                .size(SMALL)
                .color(t.soft)
                .into(),
        ],
    )
}

fn layers(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let line = |cells: [String; 6], color: Color, bold: bool| {
        let font = if bold { SEMIBOLD } else { theme::SANS };
        row(cells.into_iter().enumerate().map(|(i, c)| {
            text(c)
                .size(SMALL)
                .font(font)
                .color(color)
                .width(FillPortion(if i == 0 || i == 5 { 5 } else { 4 }))
                .align_x(if i == 0 {
                    iced::alignment::Horizontal::Left
                } else {
                    iced::alignment::Horizontal::Right
                })
                .into()
        }))
        .spacing(8)
    };
    let head = line(
        [
            "Capa",
            "P (km/s)",
            "S (km/s)",
            "Onda P",
            "Onda S",
            "Energía (J/m³)",
        ]
        .map(String::from),
        t.soft,
        false,
    );
    let a = magnitude_to_amplitude(app.mw);
    let rows = EARTH_LAYERS.iter().enumerate().filter_map(|(i, layer)| {
        let p = calc_layer_params(i, app.f0, a)?;
        let none = || "no pasa".to_string();
        Some(
            line(
                [
                    layer.name.to_string(),
                    num(p.v_p / 1e3, 1),
                    p.v_s.map_or_else(none, |v| num(v / 1e3, 1)),
                    distance(p.lambda_p),
                    p.lambda_s.map_or_else(none, distance),
                    sci(p.em),
                ],
                t.ink,
                i == app.layer,
            )
            .into(),
        )
    });
    column![
        head,
        divider(t),
        scrollable(column(rows).spacing(8)).style(theme::scroll_style(t)),
    ]
    .spacing(8)
    .into()
}
