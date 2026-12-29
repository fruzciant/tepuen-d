use iced::widget::{button, canvas, checkbox, column, container, row, scrollable, space, text, text_input};
use iced::{Alignment, Element, Fill, Length, Padding};
use puentes_core::{TmdMode, VarGroup};

use crate::canvas::nstmd::BatchOverlayCanvas;
use crate::theme::{
    accent_box_style, checkbox_style, input_style, pill_button_style, primary_button_style,
    subpanel_style, subtle_scroll_style,
};
use crate::widgets::{MONO, badge, card, divider, fmt_disp, panel_title, section_heading, stat_tile};
use crate::{App, Message};

pub fn view(app: &App) -> Element<'_, Message> {
    let p = app.theme.palette();
    let rec = &app.recorder;
    let snap = app.current_export_snapshot();

    // 1. Deterministic 12 s 3-mode RK4 overlay comparison
    let (rd_x_tmd, rd_a_tmd) = app.batch.reductions(TmdMode::Tmd).unwrap_or((0.0, 0.0));
    let (rd_x_ns, rd_a_ns) = app.batch.reductions(TmdMode::NsTmd).unwrap_or((0.0, 0.0));

    let batch_card = card(
        p,
        column![
            row![
                panel_title(
                    p,
                    "Análisis comparativo completo (RK4 determinista · 12 s · Δt = 5 ms)",
                    Some(
                        "Superposición simultánea de Sin control, TMD tradicional y NS-TMD bajo el acelerograma actual."
                            .to_string()
                    ),
                ),
                space::horizontal(),
                button(text("Desplazamiento xs(t)").size(11).font(MONO))
                    .padding(Padding::from([5, 10]))
                    .style(pill_button_style(p, !app.batch_show_accel, p.structure))
                    .on_press(Message::SetBatchShowAccel(false)),
                button(text("Aceleración as(t)").size(11).font(MONO))
                    .padding(Padding::from([5, 10]))
                    .style(pill_button_style(p, app.batch_show_accel, p.seismic))
                    .on_press(Message::SetBatchShowAccel(true)),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            canvas(BatchOverlayCanvas {
                palette: p,
                batch: &app.batch,
                show_accel: app.batch_show_accel,
            })
            .width(Fill)
            .height(Length::Fixed(240.0)),
            row![
                stat_tile(
                    p,
                    "Pico |xs| Sin control",
                    fmt_disp(app.batch.none.max_xs),
                    "",
                    p.ink_muted,
                ),
                stat_tile(
                    p,
                    "Pico |xs| TMD",
                    fmt_disp(app.batch.tmd.max_xs),
                    format!("({:+.1}%)", -rd_x_tmd),
                    p.tmd,
                ),
                stat_tile(
                    p,
                    "Pico |xs| NS-TMD",
                    fmt_disp(app.batch.nstmd.max_xs),
                    format!("({:+.1}%)", -rd_x_ns),
                    p.nstmd,
                ),
                stat_tile(
                    p,
                    "Reducción acel. TMD",
                    format!("{:+.1}%", -rd_a_tmd),
                    "",
                    p.tmd,
                ),
                stat_tile(
                    p,
                    "Reducción acel. NS-TMD",
                    format!("{:+.1}%", -rd_a_ns),
                    "",
                    if app.batch.nstmd_stable { p.ok } else { p.nstmd },
                ),
            ]
            .spacing(8),
        ]
        .spacing(10),
    );

    // 2. Study lifecycle bar
    let study_bar: Element<'_, Message> = if !rec.active {
        container(
            row![
                text_input(
                    "Nombre del estudio (ej. Análisis NS-TMD en Suelo Arcilloso)",
                    &app.study_name_input,
                )
                .on_input(Message::SetStudyNameInput)
                .on_submit(Message::StartStudy)
                .padding(8)
                .size(12)
                .style(input_style(p))
                .width(Fill),
                button(text("Iniciar estudio").size(12).font(MONO))
                    .padding(Padding::from([8, 16]))
                    .style(primary_button_style(p, p.ok))
                    .on_press_maybe(
                        (!app.study_name_input.trim().is_empty()).then_some(Message::StartStudy)
                    ),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding(10)
        .width(Fill)
        .style(move |_| subpanel_style(p))
        .into()
    } else {
        container(
            row![
                badge(p, "ESTUDIO ACTIVO", p.ok),
                text(&rec.study_name).size(13).color(p.ink),
                text(format!(
                    "· {} prueba{}",
                    rec.trials.len(),
                    if rec.trials.len() == 1 { "" } else { "s" }
                ))
                .size(11)
                .font(MONO)
                .color(p.ink_muted),
                space::horizontal(),
                button(text("Cerrar estudio").size(11).font(MONO))
                    .padding(Padding::from([5, 10]))
                    .style(pill_button_style(p, false, p.nstmd))
                    .on_press(Message::CloseStudy),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding(10)
        .width(Fill)
        .style(move |_| accent_box_style(p, p.ok))
        .into()
    };

    // 3. Variable selection grid (6 groups, all 36 domain variables)
    let mut groups_col = column![section_heading(
        p,
        "VARIABLES A REGISTRAR EN CADA PRUEBA"
    )]
    .spacing(8);

    for group in VarGroup::ALL {
        let g_col = match group {
            VarGroup::SeismicInput => p.seismic,
            VarGroup::SoilAndWave => p.ok,
            VarGroup::Structure => p.structure,
            VarGroup::ControlSystem => p.tmd,
            VarGroup::SeismographOutputs => p.rayleigh,
            VarGroup::BatchReductionOutputs => p.ok,
        };

        let all_on = group.vars().iter().all(|k| rec.selection.contains(*k));
        let g_hdr = row![
            text(group.title()).size(11).font(MONO).color(g_col),
            space::horizontal(),
            button(text(if all_on { "Ninguna" } else { "Todas" }).size(10).font(MONO))
                .padding(Padding::from([2, 7]))
                .style(pill_button_style(p, false, g_col))
                .on_press(Message::SelectVarGroup(group, !all_on)),
        ]
        .align_y(Alignment::Center);

        let mut rows_col = column![g_hdr].spacing(5);
        for chunk in group.vars().chunks(3) {
            let mut r = row![].spacing(8);
            for &key in chunk {
                let checked = rec.selection.contains(key);
                let cb = checkbox(checked)
                    .label(format!("{} [{}]", key.label(), key.unit()))
                    .size(14)
                    .text_size(11)
                    .style(checkbox_style(p, g_col))
                    .on_toggle(move |_| Message::ToggleExportVar(key));
                r = r.push(container(cb).width(Fill));
            }
            // Pad incomplete row
            for _ in chunk.len()..3 {
                r = r.push(space::horizontal().width(Fill));
            }
            rows_col = rows_col.push(r);
        }

        groups_col = groups_col.push(
            container(rows_col)
                .padding(10)
                .width(Fill)
                .style(move |_| subpanel_style(p)),
        );
    }

    // 4. Right column: Trial recorder + Live preview + Recorded trials + Export buttons
    let mut preview_rows = column![].spacing(3);
    for key in rec.selection.ordered_keys() {
        let val = snap.value_of(key).display_compact();
        preview_rows = preview_rows.push(
            row![
                text(key.label()).size(10).color(p.ink_muted),
                space::horizontal(),
                text(format!("{val} {}", key.unit()))
                    .size(10)
                    .font(MONO)
                    .color(p.ink),
            ]
            .spacing(6),
        );
    }

    let can_record = rec.active && rec.selection.count() > 0;
    let recorder_box = container(
        column![
            section_heading(p, "REGISTRAR PRUEBA"),
            text_input(
                &format!("Etiqueta (por defecto: Prueba {})", rec.trials.len() + 1),
                &app.trial_label_input,
            )
            .on_input(Message::SetTrialLabelInput)
            .on_submit(Message::RecordTrial)
            .padding(7)
            .size(11)
            .style(input_style(p))
            .width(Fill),
            text(format!(
                "Vista previa ({} variables seleccionadas):",
                rec.selection.count()
            ))
            .size(10)
            .color(p.ink_dim),
            container(
                scrollable(preview_rows)
                    .height(Length::Fixed(140.0))
                    .style(subtle_scroll_style(p))
            )
            .padding(8)
            .width(Fill)
            .style(move |_| container::Style {
                background: Some(iced::Background::Color(p.surface)),
                border: iced::Border {
                    color: p.border,
                    width: 1.0,
                    radius: 4.0.into(),
                },
                ..Default::default()
            }),
            button(
                text("+ Registrar prueba actual")
                    .size(12)
                    .font(MONO)
                    .align_x(Alignment::Center)
                    .width(Fill),
            )
            .padding(Padding::from([8, 12]))
            .width(Fill)
            .style(primary_button_style(p, p.structure))
            .on_press_maybe(can_record.then_some(Message::RecordTrial)),
        ]
        .spacing(8),
    )
    .padding(12)
    .width(Fill)
    .style(move |_| subpanel_style(p));

    let mut trials_list = column![section_heading(
        p,
        "PRUEBAS REGISTRADAS"
    )]
    .spacing(5);
    if rec.trials.is_empty() {
        trials_list = trials_list.push(
            text("Inicia un estudio y registra configuraciones para construir la tabla comparativa.")
                .size(11)
                .color(p.ink_dim),
        );
    } else {
        for (idx, tr) in rec.trials.iter().enumerate() {
            trials_list = trials_list.push(
                container(
                    row![
                        column![
                            text(&tr.label).size(11).font(MONO).color(p.ink),
                            text(&tr.timestamp).size(9).font(MONO).color(p.ink_dim),
                        ]
                        .spacing(1),
                        space::horizontal(),
                        button(text("Eliminar").size(10).font(MONO))
                            .padding(Padding::from([3, 7]))
                            .style(pill_button_style(p, false, p.nstmd))
                            .on_press(Message::RemoveTrial(idx)),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding(Padding::from([6, 8]))
                .width(Fill)
                .style(move |_| subpanel_style(p)),
            );
        }
    }

    let can_export = !rec.trials.is_empty();
    let export_buttons = column![
        button(
            text("Exportar estudio a Excel (.xlsx)")
                .size(12)
                .font(MONO)
                .align_x(Alignment::Center)
                .width(Fill),
        )
        .padding(Padding::from([10, 12]))
        .width(Fill)
        .style(primary_button_style(p, p.ok))
        .on_press_maybe(can_export.then_some(Message::ExportXlsx)),
        button(
            text("Exportar tabla a CSV (.csv)")
                .size(11)
                .font(MONO)
                .align_x(Alignment::Center)
                .width(Fill),
        )
        .padding(Padding::from([7, 12]))
        .width(Fill)
        .style(pill_button_style(p, false, p.structure))
        .on_press_maybe(can_export.then_some(Message::ExportCsv)),
        text("El archivo Excel incluye 3 hojas: Estudio (metadatos), Datos (pruebas registradas) y Series_Batch (comparativa completa de 12 s).")
            .size(10)
            .color(p.ink_dim),
    ]
    .spacing(7);

    let mut right_col = column![recorder_box, divider(p), trials_list, divider(p), export_buttons]
        .spacing(10)
        .width(Length::Fixed(335.0));

    if let Some((is_err, msg)) = &app.export_status {
        let col = if *is_err { p.nstmd } else { p.ok };
        right_col = right_col.push(
            container(text(msg).size(11).font(MONO).color(col))
                .padding(8)
                .width(Fill)
                .style(move |_| accent_box_style(p, col)),
        );
    }

    let study_card = card(
        p,
        column![
            panel_title(
                p,
                "Recolección experimental y exportación de datos",
                Some(
                    "Registra múltiples configuraciones de suelo, magnitud y amortiguador para exportar un libro .xlsx o archivo .csv nativo."
                        .to_string()
                ),
            ),
            study_bar,
            row![groups_col.width(Fill), right_col].spacing(14),
        ]
        .spacing(12),
    );

    scrollable(column![batch_card, study_card].spacing(14).padding(16))
        .height(Fill)
        .style(subtle_scroll_style(p))
        .into()
}
