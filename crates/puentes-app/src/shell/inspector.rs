//! Controls on the right. Each section only shows what changes its own results.
use iced::widget::{
    button, checkbox, column, container, pick_list, radio, row, scrollable, space, text,
};
use iced::{Center, Element, Fill};
use puentes_core::{MW_RANGE, MW_REGRESSION_MIN, SCENARIO_PRESETS, SoilKind, TmdMode, VarGroup};

use super::timeline::surface_choice;
use crate::theme::{self, SMALL};
use crate::views::waves::Tab;
use crate::widgets::{Param, divider, group, num, param, segmented};
use crate::{App, Message, Section};

pub fn view(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let groups = match app.section {
        Section::Bridge => vec![scenario(app), earthquake(app), control(app), advanced(app)],
        Section::Waves if app.tab == Tab::Speed => vec![medium(app), wave(app)],
        Section::Waves => vec![wave(app)],
        Section::Soils => vec![surface(app), wave(app), amplification(app), modes(app)],
        Section::Compare => vec![
            scenario(app),
            earthquake(app),
            group("Control", alpha(app)).into(),
            advanced(app),
        ],
        Section::Study => vec![
            scenario(app),
            earthquake(app),
            control(app),
            advanced(app),
            variables(app),
        ],
    };
    let mut content = column![].spacing(20).padding(20);
    for (i, g) in groups.into_iter().enumerate() {
        if i > 0 {
            content = content.push(divider(t));
        }
        content = content.push(g);
    }
    container(
        scrollable(content)
            .height(Fill)
            .style(theme::scroll_style(t)),
    )
    .width(300)
    .style(theme::fill(t.bg))
    .into()
}

fn surface(app: &App) -> Element<'_, Message> {
    group("Onda superficial", vec![surface_choice(app, Fill)]).into()
}

fn wave(app: &App) -> Element<'_, Message> {
    group("Sismo", magnitude_and_frequency(app)).into()
}

fn medium(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    group(
        "Medio",
        vec![
            param(
                t,
                Param {
                    label: "Densidad ρ",
                    value: app.rho,
                    range: (1000.0, 5000.0),
                    step: 50.0,
                    shown: format!("{} kg/m³", num(app.rho, 0)),
                },
                Message::SetDensity,
            ),
            param(
                t,
                Param {
                    label: "Rigidez G",
                    value: app.g_gpa,
                    range: (1.0, 100.0),
                    step: 1.0,
                    shown: format!("{} GPa", num(app.g_gpa, 0)),
                },
                Message::SetRigidity,
            ),
        ],
    )
    .into()
}

fn amplification(app: &App) -> Element<'_, Message> {
    let items = [(SoilKind::Clay, "Arcilla"), (SoilKind::Sand, "Arena")]
        .into_iter()
        .filter_map(|(soil, label)| amplification_of(app, soil, label))
        .collect();
    group("Amplificación del suelo", items).into()
}

fn amplification_of<'a>(app: &App, soil: SoilKind, label: &'a str) -> Option<Element<'a, Message>> {
    let range = soil.meta().manual_amp_range?;
    let amp = app.amplification_of(soil);
    Some(param(
        app.tokens(),
        Param {
            label,
            value: amp,
            range,
            step: 0.01,
            shown: format!("×{}", num(amp, 2)),
        },
        move |v| Message::SetAmplification(soil, v),
    ))
}

fn variables(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let count = app.study.selection.count();
    let toggle = disclosure(
        app,
        "Variables",
        if app.variables {
            "Ocultar".to_string()
        } else {
            format!("Elegir ({count} de 36)")
        },
        Message::ToggleVariables,
    );
    if !app.variables {
        return toggle;
    }
    let groups = VarGroup::ALL.map(|g| {
        let all = g.vars().iter().all(|&k| app.study.selection.contains(k));
        column![
            row![
                text(g.title())
                    .size(SMALL)
                    .font(theme::SEMIBOLD)
                    .width(Fill),
                button(text(if all { "Ninguna" } else { "Todas" }).size(SMALL))
                    .padding(0)
                    .style(theme::text_button(t))
                    .on_press(Message::SelectGroup(g, !all)),
            ],
            column(g.vars().iter().map(|&k| {
                checkbox(app.study.selection.contains(k))
                    .label(k.label())
                    .size(17)
                    .spacing(10)
                    .text_size(SMALL)
                    .style(theme::check_style(t))
                    .on_toggle(move |_| Message::ToggleVar(k))
                    .into()
            }))
            .spacing(9),
        ]
        .spacing(10)
        .into()
    });
    column![toggle].extend(groups).spacing(18).into()
}

fn disclosure(
    app: &App,
    title: &'static str,
    action: String,
    message: Message,
) -> Element<'static, Message> {
    button(
        row![
            text(title).size(theme::BODY).font(theme::SEMIBOLD),
            space::horizontal(),
            text(action).size(SMALL),
        ]
        .align_y(Center),
    )
    .padding([4, 0])
    .style(theme::text_button(app.tokens()))
    .on_press(message)
    .into()
}

fn scenario(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    group(
        "Escenario",
        vec![
            pick_list(SCENARIO_PRESETS, app.scenario(), Message::ApplyScenario)
                .placeholder("Personalizado")
                .width(Fill)
                .padding([8, 12])
                .text_size(SMALL)
                .style(theme::pick_style(t, app.scenario().is_none()))
                .menu_style(theme::menu_style(t))
                .into(),
        ],
    )
    .into()
}

fn magnitude_and_frequency(app: &App) -> Vec<Element<'_, Message>> {
    let t = app.tokens();
    let mut items = vec![
        param(
            t,
            Param {
                label: "Magnitud",
                value: app.mw,
                range: MW_RANGE,
                step: 0.1,
                shown: num(app.mw, 1),
            },
            Message::SetMw,
        ),
        param(
            t,
            Param {
                label: "Frecuencia",
                value: app.f0,
                range: (0.5, 20.0),
                step: 0.1,
                shown: format!("{} Hz", num(app.f0, 1)),
            },
            Message::SetF0,
        ),
    ];
    if app.mw < MW_REGRESSION_MIN {
        items.insert(
            1,
            text("Por debajo de 5,0 la aceleración es una extrapolación.")
                .size(SMALL)
                .color(t.soft)
                .into(),
        );
    }
    items
}

fn earthquake(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let mut items = magnitude_and_frequency(app);
    items.push(segmented(
        t,
        &[
            (SoilKind::Rock, "Roca"),
            (SoilKind::Clay, "Arcilla"),
            (SoilKind::Sand, "Arena"),
        ],
        app.soil,
        Fill,
        Message::SetSoil,
    ));
    items.extend(amplification_of(app, app.soil, "Amplificación del suelo"));
    group("Sismo", items).into()
}

fn modes(app: &App) -> Element<'_, Message> {
    group("Control", mode_options(app)).into()
}

fn control(app: &App) -> Element<'_, Message> {
    let mut items = mode_options(app);
    if app.mode == TmdMode::NsTmd {
        items.extend(alpha(app));
    }
    group("Control", items).into()
}

fn mode_options(app: &App) -> Vec<Element<'_, Message>> {
    let t = app.tokens();
    let option = |mode: TmdMode, label: &'static str| {
        radio(label, mode, Some(app.mode), Message::SetMode)
            .size(18)
            .spacing(10)
            .text_size(SMALL)
            .style(theme::radio_style(t, t.mode(mode)))
            .into()
    };
    vec![
        option(TmdMode::None, "Sin control"),
        option(TmdMode::Tmd, "TMD, masa sintonizada"),
        option(TmdMode::NsTmd, "NS-TMD, con rigidez negativa"),
    ]
}

fn alpha(app: &App) -> Vec<Element<'_, Message>> {
    let t = app.tokens();
    let s = &app.structure;
    vec![
        param(
            t,
            Param {
                label: "Rigidez negativa α",
                value: s.alpha,
                range: (-1.0, 0.0),
                step: 0.01,
                shown: num(s.alpha, 2),
            },
            |v| Message::Tune(Knob::Alpha, v),
        ),
        text(format!(
            "Estable por encima de {}",
            num(s.stability().limit, 2)
        ))
        .size(SMALL)
        .color(t.soft)
        .into(),
    ]
}

#[derive(Debug, Clone, Copy)]
pub enum Knob {
    Mass,
    Stiffness,
    Damping,
    MassRatio,
    Tuning,
    DamperDamping,
    Alpha,
}

fn advanced(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let toggle = disclosure(
        app,
        "Ajustes avanzados",
        if app.advanced { "Ocultar" } else { "Mostrar" }.to_string(),
        Message::ToggleAdvanced,
    );
    if !app.advanced {
        return toggle;
    }
    let s = &app.structure;
    let knob = |label, value, range, step, shown, k| {
        param(
            t,
            Param {
                label,
                value,
                range,
                step,
                shown,
            },
            move |v| Message::Tune(k, v),
        )
    };
    let percent = |v: f64, d| format!("{} %", num(v * 100.0, d));
    let mut content = column![
        toggle,
        group(
            "Puente",
            vec![
                knob(
                    "Masa",
                    s.ms,
                    (1e3, 5e4),
                    500.0,
                    format!("{} t", num(s.ms / 1e3, 1)),
                    Knob::Mass
                ),
                knob(
                    "Rigidez",
                    s.ks,
                    (1e5, 2e7),
                    1e5,
                    format!("{} MN/m", num(s.ks / 1e6, 1)),
                    Knob::Stiffness
                ),
                knob(
                    "Amortiguamiento propio",
                    s.xi_s,
                    (0.005, 0.15),
                    0.005,
                    percent(s.xi_s, 1),
                    Knob::Damping
                ),
                text(format!("Oscila naturalmente a {} Hz", num(s.f_s(), 2)))
                    .size(SMALL)
                    .color(t.soft)
                    .into(),
            ],
        ),
    ]
    .spacing(20);
    if app.mode != TmdMode::None || app.section == Section::Compare {
        content = content.push(group(
            "Amortiguador",
            vec![
                knob(
                    "Relación de masas μ",
                    s.mu,
                    (0.01, 0.20),
                    0.005,
                    percent(s.mu, 1),
                    Knob::MassRatio,
                ),
                knob(
                    "Sintonía γ",
                    s.gamma,
                    (0.5, 2.0),
                    0.01,
                    num(s.gamma, 2),
                    Knob::Tuning,
                ),
                knob(
                    "Amortiguamiento ξ",
                    s.xi_d,
                    (0.01, 0.50),
                    0.01,
                    percent(s.xi_d, 0),
                    Knob::DamperDamping,
                ),
            ],
        ));
    }
    content.into()
}
