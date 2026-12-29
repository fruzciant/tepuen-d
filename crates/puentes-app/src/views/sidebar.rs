use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Fill, Length, Padding};
use puentes_core::{RICHTER_PRESETS, SCENARIO_PRESETS, SoilKind, TmdMode};

use crate::theme::{
    UiPalette, accent_box_style, pill_button_style, sidebar_style, subpanel_style,
    subtle_scroll_style,
};
use crate::widgets::{MONO, divider, metric_row, param_slider, section_heading};
use crate::{App, Message};

pub fn view(app: &App) -> Element<'_, Message> {
    let p = app.theme.palette();
    let body = app.body_wave();
    let stab = app.structure.stability();

    // 1. Quick engineering scenarios
    let mut presets_col = column![section_heading(p, "ESCENARIOS RÁPIDOS")].spacing(5);
    let mut pr_grid_1 = row![].spacing(5);
    let mut pr_grid_2 = row![].spacing(5);
    for (idx, sc) in SCENARIO_PRESETS.iter().enumerate() {
        let btn = button(
            column![
                text(sc.name).size(11).color(p.ink),
                text(sc.subtitle).size(9).font(MONO).color(p.ink_dim),
            ]
            .spacing(1),
        )
        .padding(Padding::from([6, 7]))
        .width(Fill)
        .style(pill_button_style(p, false, p.structure))
        .on_press(Message::ApplyScenario(idx));

        if idx < 2 {
            pr_grid_1 = pr_grid_1.push(btn);
        } else {
            pr_grid_2 = pr_grid_2.push(btn);
        }
    }
    presets_col = presets_col.push(pr_grid_1).push(pr_grid_2);

    // 2. Seismic parameters
    let seismic_section = column![
        section_heading(p, "PARÁMETROS SÍSMICOS"),
        param_slider(
            p,
            "Mw",
            "Magnitud",
            app.seismic_mw,
            1.0,
            9.0,
            0.1,
            format!("{:.1}", app.seismic_mw),
            "",
            p.nstmd,
            Message::SetMw,
        ),
        text(format!("Brune 1970: A_ref = {:.2e} m", body.a))
            .size(10)
            .font(MONO)
            .color(p.ink_dim),
        richter_row(app, p),
        param_slider(
            p,
            "f₀",
            "Frecuencia",
            app.f0,
            0.5,
            20.0,
            0.1,
            format!("{:.1}", app.f0),
            "Hz",
            p.seismic,
            Message::SetF0,
        ),
        param_slider(
            p,
            "ρ",
            "Densidad",
            app.rho,
            1000.0,
            5000.0,
            50.0,
            format!("{:.0}", app.rho),
            "kg/m³",
            p.structure,
            Message::SetRho,
        ),
        param_slider(
            p,
            "G",
            "Rigidez medio",
            app.g_gpa,
            1.0,
            100.0,
            1.0,
            format!("{:.0}", app.g_gpa),
            "GPa",
            p.ok,
            Message::SetG,
        ),
    ]
    .spacing(8);

    // 3. Site soil selector + manual amplification factor when applicable
    let mut soil_row = row![].spacing(5);
    for kind in SoilKind::ALL {
        let active = app.soil == kind;
        let col = p.soil_color(kind);
        soil_row = soil_row.push(
            button(
                text(kind.meta().short_label)
                    .size(10)
                    .font(MONO)
                    .align_x(Alignment::Center)
                    .width(Fill),
            )
            .padding(Padding::from([6, 4]))
            .width(Fill)
            .style(pill_button_style(p, active, col))
            .on_press(Message::SetSoil(kind)),
        );
    }

    let mut soil_section = column![
        row![
            section_heading(p, "SUELO DE EMPLAZAMIENTO"),
            space::horizontal(),
            text(format!("×{:.2}", app.effective_soil_amp()))
                .size(11)
                .font(MONO)
                .color(p.soil_color(app.soil)),
        ]
        .align_y(Alignment::Center),
        soil_row,
    ]
    .spacing(6);

    match app.soil {
        SoilKind::Sand => {
            soil_section = soil_section.push(param_slider(
                p,
                "F",
                "Amplif. arena",
                app.sand_amp,
                2.0,
                2.4,
                0.01,
                format!("×{:.2}", app.sand_amp),
                "",
                p.soil_sand,
                Message::SetSandAmp,
            ));
        }
        SoilKind::Clay => {
            soil_section = soil_section.push(param_slider(
                p,
                "F",
                "Amplif. arcilla",
                app.clay_amp,
                2.0,
                2.5,
                0.01,
                format!("×{:.2}", app.clay_amp),
                "",
                p.soil_clay,
                Message::SetClayAmp,
            ));
        }
        SoilKind::Rock => {
            soil_section = soil_section.push(
                text("Clase A (NEHRP) · Referencia base sin amplificación.")
                    .size(10)
                    .color(p.ink_dim),
            );
        }
    }

    // 4. Control mode selector
    let mut mode_col = column![section_heading(p, "MODO DE CONTROL ESTRUCTURAL")].spacing(5);
    for mode in TmdMode::ALL {
        let active = app.tmd_mode == mode;
        let col = p.mode_color(mode);
        let mut inner = column![
            row![
                text(mode.label()).size(12).font(MONO).color(if active { col } else { p.ink }),
                space::horizontal(),
                text(if active { "ACTIVO" } else { "" }).size(9).font(MONO).color(col),
            ]
            .align_y(Alignment::Center),
            text(mode.description()).size(10).color(p.ink_dim),
        ]
        .spacing(1);

        if mode == TmdMode::NsTmd && active && !stab.stable {
            inner = inner.push(
                text(format!("Inestable: α ≤ {:.3}", stab.limit))
                    .size(10)
                    .font(MONO)
                    .color(p.nstmd),
            );
        }

        mode_col = mode_col.push(
            button(inner)
                .padding(Padding::from([7, 9]))
                .width(Fill)
                .style(pill_button_style(p, active, col))
                .on_press(Message::SetTmdMode(mode)),
        );
    }

    // 5. Observed body wave readouts
    let observed_box = container(
        column![
            section_heading(p, "VARIABLES OBSERVADAS"),
            metric_row(p, "v", "Vel. onda", format!("{:.1}", body.v), "m/s", p.ok),
            metric_row(p, "f", "Frecuencia", format!("{:.2}", body.f0), "Hz", p.seismic),
            metric_row(p, "T", "Período", format!("{:.4}", body.period), "s", p.rayleigh),
            metric_row(p, "λ", "Long. onda", format!("{:.1}", body.lambda), "m", p.structure),
            metric_row(
                p,
                "fs",
                "Frec. puente",
                format!("{:.2}", app.structure.f_s()),
                "Hz",
                p.structure,
            ),
        ]
        .spacing(5),
    )
    .padding(10)
    .width(Fill)
    .style(move |_| subpanel_style(p));

    // Quick reduction readout if controlled
    let mut content = column![
        presets_col,
        divider(p),
        seismic_section,
        divider(p),
        soil_section,
        divider(p),
        mode_col,
        divider(p),
        observed_box,
    ]
    .spacing(12)
    .padding(14);

    if let Some((rd_x, rd_a)) = app.batch.reductions(app.tmd_mode) {
        let col = if rd_x >= 0.0 { p.ok } else { p.nstmd };
        content = content.push(
            container(
                column![
                    text(format!("IMPACTO {} (vs Sin control)", app.tmd_mode.label()))
                        .size(10)
                        .font(MONO)
                        .color(col),
                    row![
                        text("Δxs pico").size(11).color(p.ink_muted),
                        space::horizontal(),
                        text(format!("{:+.1}%", -rd_x)).size(12).font(MONO).color(col),
                    ],
                    row![
                        text("Δas pico").size(11).color(p.ink_muted),
                        space::horizontal(),
                        text(format!("{:+.1}%", -rd_a)).size(12).font(MONO).color(col),
                    ],
                ]
                .spacing(3),
            )
            .padding(10)
            .width(Fill)
            .style(move |_| accent_box_style(p, col)),
        );
    }

    container(
        scrollable(content)
            .height(Fill)
            .style(subtle_scroll_style(p)),
    )
    .width(Length::Fixed(288.0))
    .height(Fill)
    .style(move |_| sidebar_style(p))
    .into()
}

fn richter_row(app: &App, p: UiPalette) -> Element<'_, Message> {
    let mut r = row![].spacing(4);
    for pr in RICHTER_PRESETS {
        let active = (app.seismic_mw - pr.mw).abs() < 0.05;
        r = r.push(
            button(
                text(format!("{:.1}", pr.mw))
                    .size(10)
                    .font(MONO)
                    .align_x(Alignment::Center)
                    .width(Fill),
            )
            .padding(Padding::from([4, 2]))
            .width(Fill)
            .style(pill_button_style(p, active, p.nstmd))
            .on_press(Message::SetMw(pr.mw)),
        );
    }
    r.into()
}
