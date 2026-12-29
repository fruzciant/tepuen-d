use iced::widget::{button, canvas, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Fill, Length, Padding};
use puentes_core::{SoilKind, calc_soil_wave};

use crate::canvas::soil::{
    AmplitudeCompareCanvas, LoveWaveCanvas, RayleighWaveCanvas, SoilProfileCanvas,
};
use crate::theme::{accent_box_style, pill_button_style, subpanel_style, subtle_scroll_style};
use crate::widgets::{
    MONO, badge, card, divider, metric_row, panel_title, param_slider, section_heading, zoom_bar,
};
use crate::{App, Message, SurfaceWaveTab};

pub fn view(app: &App) -> Element<'_, Message> {
    let p = app.theme.palette();
    let a_ref = app.body_wave().a;

    let all_sw = [
        calc_soil_wave(SoilKind::Rock, app.f0, a_ref, None),
        calc_soil_wave(SoilKind::Clay, app.f0, a_ref, Some(app.clay_amp)),
        calc_soil_wave(SoilKind::Sand, app.f0, a_ref, Some(app.sand_amp)),
    ];

    let active_sw = match app.soil {
        SoilKind::Rock => all_sw[0],
        SoilKind::Clay => all_sw[1],
        SoilKind::Sand => all_sw[2],
    };
    let soil_col = p.soil_color(app.soil);

    // 1. Soil selector cards (Rock, Clay, Sand)
    let mut cards_row = row![].spacing(12);
    for (idx, kind) in SoilKind::ALL.iter().enumerate() {
        let meta = kind.meta();
        let sw = all_sw[idx];
        let active = app.soil == *kind;
        let col = p.soil_color(*kind);

        let mut body_col = column![
            row![
                text(meta.name).size(13).color(col),
                space::horizontal(),
                badge(p, meta.soil_class, col),
            ]
            .align_y(Alignment::Center),
            text(meta.description).size(11).color(p.ink_muted),
            divider(p),
            row![
                column![
                    metric_row(p, "vS", "Vel. corte", format!("{:.0}", meta.vs), "m/s", col),
                    metric_row(p, "ρ", "Densidad", format!("{:.0}", meta.rho), "kg/m³", p.ink_muted),
                ]
                .spacing(4)
                .width(Fill),
                column![
                    metric_row(
                        p,
                        "H",
                        "Humedad",
                        format!("{:.0}%", meta.humidity * 100.0),
                        "",
                        p.structure,
                    ),
                    metric_row(
                        p,
                        "F",
                        "Amplif.",
                        format!("×{:.2}", sw.amp_factor),
                        "",
                        p.nstmd,
                    ),
                ]
                .spacing(4)
                .width(Fill),
            ]
            .spacing(12),
        ]
        .spacing(7);

        if active && *kind == SoilKind::Sand {
            body_col = body_col.push(param_slider(
                p,
                "F",
                "Factor arena",
                app.sand_amp,
                2.0,
                2.4,
                0.01,
                format!("×{:.2}", app.sand_amp),
                "",
                col,
                Message::SetSandAmp,
            ));
        } else if active && *kind == SoilKind::Clay {
            body_col = body_col.push(param_slider(
                p,
                "F",
                "Factor arcilla",
                app.clay_amp,
                2.0,
                2.5,
                0.01,
                format!("×{:.2}", app.clay_amp),
                "",
                col,
                Message::SetClayAmp,
            ));
        }

        cards_row = cards_row.push(
            button(body_col)
                .padding(12)
                .width(Fill)
                .style(pill_button_style(p, active, col))
                .on_press(Message::SetSoil(*kind)),
        );
    }

    // 2. 2D Soil Profile + Bridge + Key Metrics
    let profile_metrics = container(
        column![
            container(
                column![
                    text("AMPLIFICACIÓN vs ROCA").size(10).font(MONO).color(p.ink_muted),
                    text(format!("×{:.2}", active_sw.amp_factor))
                        .size(28)
                        .font(MONO)
                        .color(soil_col),
                    text("A₂ = A₁ · √(ρ₁v₁ / ρ₂v₂)")
                        .size(10)
                        .font(MONO)
                        .color(p.ink_dim),
                ]
                .spacing(3)
                .align_x(Alignment::Center),
            )
            .padding(10)
            .width(Fill)
            .style(move |_| accent_box_style(p, soil_col)),
            section_heading(p, "PROPIEDADES DE ONDA"),
            metric_row(p, "vL", "Vel. Love", format!("{:.0}", active_sw.v_love), "m/s", soil_col),
            metric_row(p, "vR", "Vel. Rayleigh", format!("{:.1}", active_sw.v_rayleigh), "m/s", p.rayleigh),
            metric_row(p, "λL", "λ Love", format!("{:.1}", active_sw.lambda_love), "m", soil_col),
            metric_row(p, "λR", "λ Rayleigh", format!("{:.1}", active_sw.lambda_rayleigh), "m", p.rayleigh),
            metric_row(p, "AL", "Amp. Love", format!("{:.2e}", active_sw.amp_love), "m", p.tmd),
            metric_row(p, "AR", "Amp. Rayleigh", format!("{:.2e}", active_sw.amp_rayleigh), "m", p.rayleigh),
            metric_row(p, "Em", "Energía Love", format!("{:.2e}", active_sw.em_love), "J/m³", p.nstmd),
            metric_row(p, "IL", "Intensidad", format!("{:.2e}", active_sw.i_love), "W/m²", p.seismic),
        ]
        .spacing(6),
    )
    .padding(12)
    .width(Length::Fixed(275.0))
    .style(move |_| subpanel_style(p));

    let profile_card = card(
        p,
        column![
            panel_title(
                p,
                "Perfil de suelo 2D y efecto de sitio sobre el puente atirantado",
                Some(
                    "Visualización combinada de ondas Love (desplazamiento lateral en superficie) y Rayleigh (órbitas elípticas retrógradas en el estrato)."
                        .to_string()
                ),
            ),
            row![
                canvas(SoilProfileCanvas {
                    palette: p,
                    sw: active_sw,
                    time: app.live.time,
                })
                .width(Fill)
                .height(Length::Fixed(325.0)),
                profile_metrics,
            ]
            .spacing(12),
        ]
        .spacing(10),
    );

    // 3. Surface waves: Love vs Rayleigh toggle + Zoom
    let wave_tabs = row![
        button(text("Onda Love (transversal horizontal)").size(11).font(MONO))
            .padding(Padding::from([6, 12]))
            .style(pill_button_style(
                p,
                app.surface_wave_tab == SurfaceWaveTab::Love,
                soil_col
            ))
            .on_press(Message::SetSurfaceWaveTab(SurfaceWaveTab::Love)),
        button(text("Onda Rayleigh (elíptica retrógrada)").size(11).font(MONO))
            .padding(Padding::from([6, 12]))
            .style(pill_button_style(
                p,
                app.surface_wave_tab == SurfaceWaveTab::Rayleigh,
                p.rayleigh
            ))
            .on_press(Message::SetSurfaceWaveTab(SurfaceWaveTab::Rayleigh)),
        space::horizontal(),
        text(match app.surface_wave_tab {
            SurfaceWaveTab::Love => "u_y(x, t) = A_L · sin(k_L·x − ω·t)",
            SurfaceWaveTab::Rayleigh => "u_z(x, t) = −A_v · sin(k_R·x − ω·t)",
        })
        .size(11)
        .font(MONO)
        .color(p.ink_muted),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let wave_canvas: Element<'_, Message> = match app.surface_wave_tab {
        SurfaceWaveTab::Love => canvas(LoveWaveCanvas {
            palette: p,
            sw: active_sw,
            time: app.live.time,
            zoom_x: app.zoom_soil_x,
        })
        .width(Fill)
        .height(Length::Fixed(215.0))
        .into(),
        SurfaceWaveTab::Rayleigh => canvas(RayleighWaveCanvas {
            palette: p,
            sw: active_sw,
            time: app.live.time,
            zoom_x: app.zoom_soil_x,
        })
        .width(Fill)
        .height(Length::Fixed(215.0))
        .into(),
    };

    let surface_wave_card = card(
        p,
        column![
            wave_tabs,
            zoom_bar(
                p,
                "ZOOM X",
                app.zoom_soil_x,
                if app.surface_wave_tab == SurfaceWaveTab::Love {
                    soil_col
                } else {
                    p.rayleigh
                },
                Message::SetZoomSoilX,
            ),
            wave_canvas,
        ]
        .spacing(9),
    );

    // 4. Comparative bar charts + Full 3-soil data table
    let mut soil_table = column![
        row![
            col_hdr(p, "Suelo", 125.0),
            col_hdr(p, "vS [m/s]", 74.0),
            col_hdr(p, "vR [m/s]", 74.0),
            col_hdr(p, "λ_L [m]", 74.0),
            col_hdr(p, "λ_R [m]", 74.0),
            col_hdr(p, "A_Love [m]", 95.0),
            col_hdr(p, "A_Rayl [m]", 95.0),
            col_hdr(p, "Em_Love [J/m³]", 105.0),
            col_hdr(p, "Factor", 68.0),
        ]
        .spacing(6)
        .padding(Padding::from([5, 8])),
        divider(p),
    ]
    .spacing(3);

    for sw in all_sw {
        let col = p.soil_color(sw.kind);
        soil_table = soil_table.push(
            row![
                text(sw.kind.meta().name)
                    .size(11)
                    .color(col)
                    .width(Length::Fixed(125.0)),
                text(format!("{:.0}", sw.v_love))
                    .size(11)
                    .font(MONO)
                    .color(p.ink)
                    .width(Length::Fixed(74.0)),
                text(format!("{:.1}", sw.v_rayleigh))
                    .size(11)
                    .font(MONO)
                    .color(p.rayleigh)
                    .width(Length::Fixed(74.0)),
                text(format!("{:.1}", sw.lambda_love))
                    .size(11)
                    .font(MONO)
                    .color(p.ink)
                    .width(Length::Fixed(74.0)),
                text(format!("{:.1}", sw.lambda_rayleigh))
                    .size(11)
                    .font(MONO)
                    .color(p.rayleigh)
                    .width(Length::Fixed(74.0)),
                text(format!("{:.2e}", sw.amp_love))
                    .size(11)
                    .font(MONO)
                    .color(p.tmd)
                    .width(Length::Fixed(95.0)),
                text(format!("{:.2e}", sw.amp_rayleigh))
                    .size(11)
                    .font(MONO)
                    .color(p.rayleigh)
                    .width(Length::Fixed(95.0)),
                text(format!("{:.2e}", sw.em_love))
                    .size(11)
                    .font(MONO)
                    .color(p.nstmd)
                    .width(Length::Fixed(105.0)),
                text(format!("×{:.2}", sw.amp_factor))
                    .size(11)
                    .font(MONO)
                    .color(p.nstmd)
                    .width(Length::Fixed(68.0)),
            ]
            .spacing(6)
            .padding(Padding::from([4, 8])),
        );
    }

    let compare_card = card(
        p,
        column![
            panel_title(
                p,
                "Comparación directa: Roca vs Arcilla vs Arena",
                Some(
                    "Conservación del flujo energético: al reducirse la impedancia sísmica (ρ·vS) en suelos blandos, la amplitud superficial crece sustancialmente."
                        .to_string()
                ),
            ),
            row![
                canvas(AmplitudeCompareCanvas {
                    palette: p,
                    soils: all_sw,
                    is_love: true,
                })
                .width(Fill)
                .height(Length::Fixed(185.0)),
                canvas(AmplitudeCompareCanvas {
                    palette: p,
                    soils: all_sw,
                    is_love: false,
                })
                .width(Fill)
                .height(Length::Fixed(185.0)),
            ]
            .spacing(12),
            container(soil_table)
                .padding(6)
                .width(Fill)
                .style(move |_| subpanel_style(p)),
        ]
        .spacing(10),
    );

    scrollable(
        column![cards_row, profile_card, surface_wave_card, compare_card]
            .spacing(14)
            .padding(16),
    )
    .height(Fill)
    .style(subtle_scroll_style(p))
    .into()
}

fn col_hdr<'a>(p: crate::theme::UiPalette, label: &'a str, w: f32) -> Element<'a, Message> {
    text(label)
        .size(10)
        .font(MONO)
        .color(p.ink_muted)
        .width(Length::Fixed(w))
        .into()
}
