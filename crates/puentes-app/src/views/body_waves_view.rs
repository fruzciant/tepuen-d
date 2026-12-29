use iced::widget::{button, canvas, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Fill, Length, Padding};
use puentes_core::{EARTH_LAYERS, calc_layer_params};

use crate::canvas::waves::{
    BodyWaveCanvas, EarthCrossSectionCanvas, FTPeriodCanvas, LayerWaveCanvas, PhaseCanvas,
    PosTimeCanvas, VRhoCanvas,
};
use crate::theme::{accent_box_style, pill_button_style, subpanel_style, subtle_scroll_style};
use crate::widgets::{
    MONO, badge, card, divider, metric_row, panel_title, param_slider, section_heading, zoom_bar,
};
use crate::{App, Message};

pub fn view(app: &App) -> Element<'_, Message> {
    let p = app.theme.palette();
    let body = app.body_wave();
    let sel_layer = &EARTH_LAYERS[app.selected_layer];
    let sel_params = calc_layer_params(app.selected_layer, app.f0, body.a);

    // 1. Traveling wave u(x,t) + Position-Time u(0,t)
    let wave_space_card = card(
        p,
        column![
            row![
                panel_title(
                    p,
                    "Onda viajera espacial u(x, t)",
                    Some("u(x, t) = A · sin(k·x − ω·t) · Escala espacial con zoom interactivo".to_string()),
                ),
                space::horizontal(),
                badge(
                    p,
                    format!("~{:.1} ciclos", (800.0 / app.zoom_body_x) / body.lambda.max(1e-6)),
                    p.ok,
                ),
            ]
            .align_y(Alignment::Center),
            zoom_bar(p, "ZOOM X", app.zoom_body_x, p.seismic, Message::SetZoomBodyX),
            canvas(BodyWaveCanvas {
                palette: p,
                wave: body,
                time: app.live.time,
                zoom_x: app.zoom_body_x,
            })
            .width(Fill)
            .height(Length::Fixed(205.0)),
        ]
        .spacing(8),
    );

    let wave_time_card = card(
        p,
        column![
            row![
                panel_title(
                    p,
                    "Oscilación temporal u(0, t)",
                    Some("Desplazamiento de una partícula fija respecto al tiempo".to_string()),
                ),
                space::horizontal(),
                badge(
                    p,
                    format!("T = {:.3} s", body.period),
                    p.rayleigh,
                ),
            ]
            .align_y(Alignment::Center),
            zoom_bar(p, "ZOOM T", app.zoom_body_t, p.rayleigh, Message::SetZoomBodyT),
            canvas(PosTimeCanvas {
                palette: p,
                wave: body,
                history: &app.live.hist_body_pos,
                zoom_t: app.zoom_body_t,
            })
            .width(Fill)
            .height(Length::Fixed(205.0)),
        ]
        .spacing(8),
    );

    // 2. Analytical relationships: v(rho), T(f), Phase portrait, Energy density
    let analytical_row = row![
        card(
            p,
            column![
                section_heading(p, "VELOCIDAD vs DENSIDAD  v = √(G/ρ)"),
                canvas(VRhoCanvas {
                    palette: p,
                    wave: body,
                })
                .width(Fill)
                .height(Length::Fixed(165.0)),
            ]
            .spacing(6),
        ),
        card(
            p,
            column![
                section_heading(p, "PERÍODO vs FRECUENCIA  T = 1/f"),
                canvas(FTPeriodCanvas {
                    palette: p,
                    wave: body,
                })
                .width(Fill)
                .height(Length::Fixed(165.0)),
            ]
            .spacing(6),
        ),
        container(card(
            p,
            column![
                section_heading(p, "DIAGRAMA DE FASE"),
                canvas(PhaseCanvas {
                    palette: p,
                    wave: body,
                    time: app.live.time,
                })
                .width(Fill)
                .height(Length::Fixed(165.0)),
            ]
            .spacing(6),
        ))
        .width(Length::Fixed(230.0)),
    ]
    .spacing(12);

    // Energy density bar summary
    let energy_card = card(
        p,
        row![
            column![
                section_heading(p, "DENSIDAD DE ENERGÍA E INTENSIDAD DE LA ONDA"),
                text("En una onda armónica viajera: Ec = Ep y Em = Ec + Ep = 2·Ec")
                    .size(11)
                    .color(p.ink_muted),
            ]
            .spacing(3),
            space::horizontal(),
            energy_chip(p, "Ec Cinética", format!("{:.2e} J/m³", body.ec), p.structure),
            energy_chip(p, "Ep Potencial", format!("{:.2e} J/m³", body.ep), p.ok),
            energy_chip(p, "Em Mecánica", format!("{:.2e} J/m³", body.em), p.tmd),
            energy_chip(p, "I Intensidad", format!("{:.2e} W/m²", body.intensity), p.seismic),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    );

    // 3. Interactive Earth Interior Cross-Section + Layer Inspector + P/S Waves
    let earth_controls = row![
        param_slider(
            p,
            "Epi",
            "Epicentro X",
            app.epic_x,
            10.0,
            90.0,
            1.0,
            format!("{:.0}%", app.epic_x),
            "",
            p.tmd,
            Message::SetEpicX,
        ),
        param_slider(
            p,
            "Pte",
            "Puente X",
            app.bridge_x,
            15.0,
            85.0,
            1.0,
            format!("{:.0}%", app.bridge_x),
            "",
            p.structure,
            Message::SetBridgeX,
        ),
        param_slider(
            p,
            "H",
            "Prof. hipocentro",
            app.hypo_depth,
            5.0,
            90.0,
            1.0,
            format!("{:.0}%", app.hypo_depth),
            "",
            p.nstmd,
            Message::SetHypoDepth,
        ),
    ]
    .spacing(16);

    let layer_info_box = container(
        column![
            row![
                text(sel_layer.name).size(13).font(MONO).color(p.structure),
                space::horizontal(),
                text(format!("{}–{} km", sel_layer.depth_km.0, sel_layer.depth_km.1))
                    .size(10)
                    .font(MONO)
                    .color(p.ink_muted),
            ],
            divider(p),
            metric_row(p, "Est", "Estado", sel_layer.state.to_string(), "", p.ink),
            metric_row(p, "T", "Temperatura", sel_layer.temp.to_string(), "", p.nstmd),
            metric_row(p, "P", "Presión", sel_layer.pressure.to_string(), "", p.seismic),
            metric_row(p, "ρ", "Densidad", sel_layer.density_label.to_string(), "", p.structure),
            metric_row(p, "Hum", "Humedad", sel_layer.humidity.to_string(), "", p.ok),
            metric_row(p, "vP", "Onda P", format!("{:.1}", sel_layer.v_p_kms), "km/s", p.seismic),
            metric_row(
                p,
                "vS",
                "Onda S",
                sel_layer
                    .v_s_kms
                    .map(|v| format!("{v:.1}"))
                    .unwrap_or_else(|| "Bloqueada".to_string()),
                if sel_layer.v_s_kms.is_some() { "km/s" } else { "" },
                p.rayleigh,
            ),
            container(text(sel_layer.wave_note).size(10).color(p.ink_muted))
                .padding(8)
                .width(Fill)
                .style(move |_| accent_box_style(p, p.structure)),
        ]
        .spacing(6),
    )
    .padding(12)
    .width(Length::Fixed(275.0))
    .style(move |_| subpanel_style(p));

    // Layer selector strip + P/S wave side-by-side
    let mut layer_tabs = row![].spacing(5);
    for (idx, layer) in EARTH_LAYERS.iter().enumerate().skip(1) {
        let active = app.selected_layer == idx;
        layer_tabs = layer_tabs.push(
            button(text(layer.name).size(10).font(MONO))
                .padding(Padding::from([4, 8]))
                .style(pill_button_style(p, active, p.structure))
                .on_press(Message::SelectEarthLayer(idx)),
        );
    }

    let layer_waves_row = row![
        canvas(LayerWaveCanvas {
            palette: p,
            layer_wave: sel_params,
            is_p_wave: true,
            time: app.live.time,
            zoom_x: app.zoom_layer_x,
        })
        .width(Fill)
        .height(Length::Fixed(140.0)),
        canvas(LayerWaveCanvas {
            palette: p,
            layer_wave: sel_params,
            is_p_wave: false,
            time: app.live.time,
            zoom_x: app.zoom_layer_x,
        })
        .width(Fill)
        .height(Length::Fixed(140.0)),
    ]
    .spacing(12);

    // Compact table of all 7 Earth subsurface layers
    let mut table_col = column![
        row![
            table_hdr(p, "Capa", 150.0),
            table_hdr(p, "vP [km/s]", 76.0),
            table_hdr(p, "vS [km/s]", 76.0),
            table_hdr(p, "λ [km]", 76.0),
            table_hdr(p, "a_max [m/s²]", 104.0),
            table_hdr(p, "Em [J/m³]", 104.0),
        ]
        .spacing(6)
        .padding(Padding::from([4, 8])),
        divider(p),
    ]
    .spacing(2);

    for idx in 1..EARTH_LAYERS.len() {
        if let Some(lp) = calc_layer_params(idx, app.f0, body.a) {
            let layer = &EARTH_LAYERS[idx];
            let active = idx == app.selected_layer;
            let r = row![
                text(layer.name)
                    .size(11)
                    .color(if active { p.structure } else { p.ink })
                    .width(Length::Fixed(150.0)),
                text(format!("{:.2}", lp.v_p / 1000.0))
                    .size(11)
                    .font(MONO)
                    .color(p.seismic)
                    .width(Length::Fixed(76.0)),
                text(
                    lp.v_s
                        .map(|v| format!("{:.2}", v / 1000.0))
                        .unwrap_or_else(|| "—".to_string())
                )
                .size(11)
                .font(MONO)
                .color(if lp.v_s.is_some() { p.rayleigh } else { p.nstmd })
                .width(Length::Fixed(76.0)),
                text(format!("{:.2}", lp.lambda_primary / 1000.0))
                    .size(11)
                    .font(MONO)
                    .color(p.structure)
                    .width(Length::Fixed(76.0)),
                text(format!("{:.2e}", lp.a_max))
                    .size(11)
                    .font(MONO)
                    .color(p.ink)
                    .width(Length::Fixed(104.0)),
                text(format!("{:.2e}", lp.em))
                    .size(11)
                    .font(MONO)
                    .color(p.tmd)
                    .width(Length::Fixed(104.0)),
            ]
            .spacing(6)
            .padding(Padding::from([4, 8]));

            table_col = table_col.push(
                button(r)
                    .padding(0)
                    .width(Fill)
                    .style(pill_button_style(p, active, p.structure))
                    .on_press(Message::SelectEarthLayer(idx)),
            );
        }
    }

    let earth_card = card(
        p,
        column![
            panel_title(
                p,
                "Propagación sísmica en el interior terrestre (Ondas P y S)",
                Some(
                    "Haz clic sobre cualquier estrato o fila de la tabla para inspeccionar sus velocidades y el bloqueo de ondas S en el núcleo externo."
                        .to_string()
                ),
            ),
            earth_controls,
            row![
                canvas(EarthCrossSectionCanvas {
                    palette: p,
                    wave: body,
                    time: app.live.time,
                    epic_x: app.epic_x,
                    bridge_x: app.bridge_x,
                    hypo_depth: app.hypo_depth,
                    selected_layer: app.selected_layer,
                    mode: app.tmd_mode,
                    on_select_layer: Message::SelectEarthLayer,
                })
                .width(Fill)
                .height(Length::Fixed(330.0)),
                layer_info_box,
            ]
            .spacing(12),
            layer_tabs,
            zoom_bar(p, "ZOOM X (P/S)", app.zoom_layer_x, p.seismic, Message::SetZoomLayerX),
            layer_waves_row,
            container(table_col)
                .padding(6)
                .width(Fill)
                .style(move |_| subpanel_style(p)),
        ]
        .spacing(10),
    );

    scrollable(
        column![
            row![wave_space_card, wave_time_card].spacing(12),
            analytical_row,
            energy_card,
            earth_card,
        ]
        .spacing(14)
        .padding(16),
    )
    .height(Fill)
    .style(subtle_scroll_style(p))
    .into()
}

fn energy_chip<'a>(
    p: crate::theme::UiPalette,
    label: &'a str,
    val: String,
    accent: iced::Color,
) -> Element<'a, Message> {
    container(
        column![
            text(label).size(10).color(p.ink_muted),
            text(val).size(12).font(MONO).color(accent),
        ]
        .spacing(2),
    )
    .padding(Padding::from([6, 10]))
    .style(move |_| subpanel_style(p))
    .into()
}

fn table_hdr<'a>(p: crate::theme::UiPalette, label: &'a str, w: f32) -> Element<'a, Message> {
    text(label)
        .size(10)
        .font(MONO)
        .color(p.ink_muted)
        .width(Length::Fixed(w))
        .into()
}
