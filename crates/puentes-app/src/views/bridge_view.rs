use iced::widget::{button, canvas, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Fill, Length, Padding};
use puentes_core::TmdMode;

use crate::canvas::bridge::BridgeCanvas;
use crate::canvas::nstmd::NsTmdDiagramCanvas;
use crate::canvas::seismograph::{ChannelData, LiveResponseCanvas, SeismographCanvas};
use crate::theme::{accent_box_style, pill_button_style, subpanel_style, subtle_scroll_style};
use crate::widgets::{
    MONO, badge, card, fmt_disp, metric_row, panel_title, param_slider, section_heading, stat_tile,
};
use crate::{App, Message};

pub fn view(app: &App) -> Element<'_, Message> {
    let p = app.theme.palette();
    let s = &app.structure;
    let stab = s.stability();
    let mode_col = p.mode_color(app.tmd_mode);
    let soil_amp = app.effective_soil_amp();

    // 1. Hero Card: Live Cable-Stayed Bridge Animation
    let bridge_header = row![
        panel_title(
            p,
            "Puente atirantado — Respuesta estructural en tiempo real",
            Some(format!(
                "Integración RK4 (Δt ≤ 2 ms) · Ondícula de Ricker Mw {:.1} · Suelo {} (×{:.2})",
                app.seismic_mw,
                app.soil.meta().name,
                soil_amp
            )),
        ),
        space::horizontal(),
        button(text("Repetir pulso sísmico").size(11).font(MONO))
            .padding(Padding::from([5, 10]))
            .style(pill_button_style(p, false, p.structure))
            .on_press(Message::ReplayPulse),
        badge(p, app.tmd_mode.label(), mode_col),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let bridge_canvas = canvas(BridgeCanvas {
        palette: p,
        live_xs: app.live.current_xs(),
        live_xd: app.live.current_xd(),
        xs_scale: app.live.max_struct,
        mode: app.tmd_mode,
        soil: app.soil,
        amp_factor: soil_amp,
        time: app.live.time,
        stable: stab.stable,
    })
    .width(Fill)
    .height(Length::Fixed(310.0));

    let kpi_strip = row![
        stat_tile(
            p,
            "Desplazamiento actual xs",
            fmt_disp(app.live.current_xs()),
            "",
            p.structure,
        ),
        stat_tile(
            p,
            "Pico observado |xs|",
            fmt_disp(app.live.max_struct),
            "",
            mode_col,
        ),
        stat_tile(
            p,
            "Pico amortiguador |xd|",
            fmt_disp(app.live.max_xd_safe()),
            "",
            p.ok,
        ),
        stat_tile(
            p,
            "Pico suelo |ẍg|",
            format!("{:.2e}", app.live.max_ground),
            "m/s²",
            p.seismic,
        ),
        stat_tile(
            p,
            "Tiempo de simulación",
            format!("{:.2}", app.live.time),
            "s",
            p.ink,
        ),
    ]
    .spacing(8);

    let bridge_card = card(
        p,
        column![bridge_header, bridge_canvas, kpi_strip].spacing(10),
    );

    // 2. Three-channel real-time seismograph
    let seismo_card = card(
        p,
        column![
            row![
                panel_title(
                    p,
                    "Sismógrafo multicanal en tiempo real",
                    Some(
                        "Canal 1: aceleración del suelo ẍg(t) · Canal 2: desplazamiento del tablero xs(t) · Canal 3: masa disipadora xd(t)"
                            .to_string()
                    ),
                ),
                space::horizontal(),
                badge(p, "Ventana 12 s", p.ink_muted),
            ]
            .align_y(Alignment::Center),
            canvas(SeismographCanvas {
                palette: p,
                time: app.live.time,
                window_sec: 12.0,
                channels: [
                    ChannelData {
                        label: "ẍg(t)",
                        unit: "m/s²",
                        color: p.seismic,
                        history: &app.live.hist_ground,
                        max_val: app.live.max_ground,
                    },
                    ChannelData {
                        label: "xs(t)",
                        unit: "m",
                        color: p.structure,
                        history: &app.live.hist_struct,
                        max_val: app.live.max_struct,
                    },
                    ChannelData {
                        label: "xd(t)",
                        unit: "m",
                        color: mode_col,
                        history: &app.live.hist_tmd,
                        max_val: app.live.max_tmd,
                    },
                ],
            })
            .width(Fill)
            .height(Length::Fixed(285.0)),
        ]
        .spacing(10),
    );

    // 3. NS-TMD Engineering Workbench: Controls | Live traces | Mechanical Diagram & Equations
    let struct_sliders = container(
        column![
            section_heading(p, "ESTRUCTURA (SDOF)"),
            param_slider(
                p,
                "ms",
                "Masa",
                s.ms,
                1000.0,
                50_000.0,
                500.0,
                format!("{:.1} t", s.ms / 1000.0),
                "",
                p.structure,
                Message::SetMs,
            ),
            param_slider(
                p,
                "ks",
                "Rigidez",
                s.ks / 1e6,
                0.1,
                20.0,
                0.1,
                format!("{:.2}", s.ks / 1e6),
                "MN/m",
                p.structure,
                |v| Message::SetKs(v * 1e6),
            ),
            param_slider(
                p,
                "ξs",
                "Amort. propio",
                s.xi_s,
                0.005,
                0.15,
                0.005,
                format!("{:.1}%", s.xi_s * 100.0),
                "",
                p.structure,
                Message::SetXiS,
            ),
            text(format!(
                "ωs = {:.2} rad/s · fs = {:.3} Hz · Ts = {:.3} s",
                s.omega_s(),
                s.f_s(),
                s.period_s()
            ))
            .size(10)
            .font(MONO)
            .color(p.ink_dim),
        ]
        .spacing(7),
    )
    .padding(10)
    .width(Fill)
    .style(move |_| subpanel_style(p));

    let tmd_sliders = container(
        column![
            section_heading(p, "AMORTIGUADOR TMD / NS-TMD"),
            param_slider(
                p,
                "μ",
                "Relación masa",
                s.mu,
                0.01,
                0.20,
                0.005,
                format!("{:.1}%", s.mu * 100.0),
                "",
                p.ok,
                Message::SetMu,
            ),
            param_slider(
                p,
                "γ",
                "Sintonía frec.",
                s.gamma,
                0.50,
                2.00,
                0.01,
                format!("{:.2}", s.gamma),
                "",
                p.ok,
                Message::SetGamma,
            ),
            param_slider(
                p,
                "ξd",
                "Amort. TMD",
                s.xi_d,
                0.01,
                0.50,
                0.01,
                format!("{:.0}%", s.xi_d * 100.0),
                "",
                p.ok,
                Message::SetXiD,
            ),
            text(format!(
                "md = {:.0} kg · kd = {:.1} kN/m · cd = {:.0} N·s/m",
                s.md(),
                s.kd() / 1e3,
                s.cd()
            ))
            .size(10)
            .font(MONO)
            .color(p.ink_dim),
        ]
        .spacing(7),
    )
    .padding(10)
    .width(Fill)
    .style(move |_| subpanel_style(p));

    let stab_col = if stab.stable { p.ok } else { p.nstmd };
    let ns_sliders = container(
        column![
            section_heading(p, "RIGIDEZ NEGATIVA (NS-TMD)"),
            param_slider(
                p,
                "α",
                "kn / kd",
                s.alpha,
                -0.95,
                0.0,
                0.01,
                format!("{:.2}", s.alpha),
                "",
                p.nstmd,
                Message::SetAlpha,
            ),
            container(
                column![
                    text(if stab.stable {
                        "Condición de estabilidad cumplida"
                    } else {
                        "INESTABLE — Ajusta α por encima del límite"
                    })
                    .size(10)
                    .font(MONO)
                    .color(stab_col),
                    text(format!(
                        "α = {:.2} > −1/(1+μγ²) = {:.3} (margen {:+.3})",
                        s.alpha, stab.limit, stab.margin
                    ))
                    .size(10)
                    .font(MONO)
                    .color(p.ink_muted),
                    text(format!("kn = {:.2} kN/m", s.kn() / 1e3))
                        .size(10)
                        .font(MONO)
                        .color(p.nstmd),
                ]
                .spacing(2),
            )
            .padding(8)
            .width(Fill)
            .style(move |_| accent_box_style(p, stab_col)),
        ]
        .spacing(7),
    )
    .padding(10)
    .width(Fill)
    .style(move |_| subpanel_style(p));

    let left_col = column![struct_sliders, tmd_sliders, ns_sliders]
        .spacing(10)
        .width(Length::Fixed(270.0));

    let live_curves_col = column![
        canvas(LiveResponseCanvas {
            palette: p,
            label: "xs(t) — Desplazamiento estructura (punteado: Sin control)",
            unit: "m",
            color: mode_col,
            time: app.live.time,
            window_sec: 12.0,
            history: &app.live.hist_struct,
            ref_t: Some(&app.batch.none.t),
            ref_y: Some(&app.batch.none.xs),
        })
        .width(Fill)
        .height(Length::Fixed(165.0)),
        canvas(LiveResponseCanvas {
            palette: p,
            label: "xd(t) — Desplazamiento de la masa disipadora",
            unit: "m",
            color: p.ok,
            time: app.live.time,
            window_sec: 12.0,
            history: &app.live.hist_tmd,
            ref_t: None,
            ref_y: None,
        })
        .width(Fill)
        .height(Length::Fixed(155.0)),
        canvas(LiveResponseCanvas {
            palette: p,
            label: "ẍg(t) — Aceleración sísmica de entrada (Ricker × suelo)",
            unit: "m/s²",
            color: p.seismic,
            time: app.live.time,
            window_sec: 12.0,
            history: &app.live.hist_ground,
            ref_t: None,
            ref_y: None,
        })
        .width(Fill)
        .height(Length::Fixed(155.0)),
    ]
    .spacing(10)
    .width(Fill);

    let diagram_col = column![
        container(
            column![
                section_heading(p, "ESQUEMA MECÁNICO"),
                canvas(NsTmdDiagramCanvas {
                    palette: p,
                    mode: app.tmd_mode,
                    stable: stab.stable,
                    alpha: s.alpha,
                })
                .width(Fill)
                .height(Length::Fixed(245.0)),
            ]
            .spacing(6),
        )
        .padding(10)
        .width(Fill)
        .style(move |_| subpanel_style(p)),
        container(
            column![
                section_heading(p, "ECUACIONES DE MOVIMIENTO"),
                text("ms·ẍs + cs·ẋs + ks·xs + cd(ẋs−ẋd) + kd(xs−xd) = −ms·ẍg")
                    .size(10)
                    .font(MONO)
                    .color(p.structure),
                text(if app.tmd_mode == TmdMode::NsTmd {
                    "md·ẍd + cd(ẋd−ẋs) + kd(xd−xs) + kn·xd = −md·ẍg"
                } else {
                    "md·ẍd + cd(ẋd−ẋs) + kd(xd−xs) = −md·ẍg"
                })
                .size(10)
                .font(MONO)
                .color(p.ok),
                metric_row(p, "ωs", "Frec. estructura", format!("{:.2}", s.omega_s()), "rad/s", p.structure),
                metric_row(p, "ωd", "Frec. TMD", format!("{:.2}", s.omega_d()), "rad/s", p.ok),
                metric_row(p, "cs", "Amort. estructura", format!("{:.0}", s.cs()), "N·s/m", p.structure),
                metric_row(p, "cd", "Amort. TMD", format!("{:.0}", s.cd()), "N·s/m", p.tmd),
            ]
            .spacing(5),
        )
        .padding(10)
        .width(Fill)
        .style(move |_| subpanel_style(p)),
    ]
    .spacing(10)
    .width(Length::Fixed(265.0));

    let nstmd_card = card(
        p,
        column![
            row![
                panel_title(
                    p,
                    "Sintonización del disipador (SDOF / TMD / NS-TMD)",
                    Some(
                        "La rigidez negativa kn amplifica la carrera relativa del disipador sin incrementar su masa, elevando la energía disipada por cd."
                            .to_string()
                    ),
                ),
                space::horizontal(),
                badge(
                    p,
                    if app.tmd_mode == TmdMode::NsTmd {
                        if stab.stable { "ESTABLE" } else { "INESTABLE" }
                    } else {
                        app.tmd_mode.label()
                    },
                    if app.tmd_mode == TmdMode::NsTmd { stab_col } else { mode_col }
                ),
            ]
            .align_y(Alignment::Center),
            row![left_col, live_curves_col, diagram_col].spacing(12),
        ]
        .spacing(12),
    );

    scrollable(
        column![bridge_card, seismo_card, nstmd_card]
            .spacing(14)
            .padding(16),
    )
    .height(Fill)
    .style(subtle_scroll_style(p))
    .into()
}

trait LiveExt {
    fn max_xd_safe(&self) -> f64;
}

impl LiveExt for puentes_core::LiveSimulator {
    fn max_xd_safe(&self) -> f64 {
        self.max_tmd
    }
}
