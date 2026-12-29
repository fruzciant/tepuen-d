//! Recorded trials side by side. The first column always shows the open configuration, so the
//! table says what would be recorded before pressing the button.
use iced::alignment::Horizontal;
use iced::widget::scrollable::{Direction, Scrollbar, Viewport};
use iced::widget::{button, column, container, row, scrollable, space, text, text_input};
use iced::{Center, Element, Fill, Shrink};
use puentes_core::{CellValue, ExportSnapshot, VarGroup, VarKey};

use crate::theme::{self, BODY, MEDIUM, SEMIBOLD, SMALL, Tokens};
use crate::widgets::{divider, num};
use crate::{App, Format, Message, Notice};

pub const HEAD_SCROLL: &str = "study-head";
pub const BODY_SCROLL: &str = "study-body";

const LABELS: f32 = 268.0;
const COLUMN: f32 = 128.0;
const ROW: f32 = 30.0;
const GROUP: f32 = 42.0;

/// Results first, then what produced them.
const ORDER: [VarGroup; 6] = [
    VarGroup::BatchReductionOutputs,
    VarGroup::SeismographOutputs,
    VarGroup::SeismicInput,
    VarGroup::SoilAndWave,
    VarGroup::ControlSystem,
    VarGroup::Structure,
];

pub fn view(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    column![toolbar(app), divider(t), table(app), divider(t)].into()
}

fn toolbar(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let ready = !app.study.trials.is_empty() && app.study.selection.count() > 0;
    let export = |label, format| {
        button(text(label).size(SMALL).wrapping(text::Wrapping::None))
            .padding([8, 14])
            .style(theme::outline_button(t))
            .on_press_maybe(ready.then_some(Message::Export(format)))
    };
    row![
        container(
            container(
                text_input("Nombre del estudio", &app.study.study_name)
                    .on_input(Message::NameStudy)
                    .size(BODY)
                    .padding([7, 12])
                    .style(theme::input_style(t)),
            )
            .max_width(320),
        )
        .width(Fill),
        export("Exportar a CSV", Format::Csv),
        export("Exportar a Excel", Format::Excel),
    ]
    .spacing(10)
    .align_y(Center)
    .padding([16, 24])
    .into()
}

/// Unit used on screen, with the factor that takes the stored value to it.
fn unit(key: VarKey) -> (f64, &'static str) {
    match key {
        VarKey::ARef => (1e6, "µm"),
        VarKey::MaxXs | VarKey::MaxXd | VarKey::MaxXsNone | VarKey::MaxXsAct => (1e3, "mm"),
        key => (1.0, key.unit()),
    }
}

fn shown(key: VarKey, snapshot: &ExportSnapshot) -> String {
    let v = match snapshot.value_of(key) {
        CellValue::Text(s) => return s,
        CellValue::Number(v) => v * unit(key).0,
    };
    let decimals = match v.abs() {
        _ if matches!(key, VarKey::Alpha | VarKey::StabLimit | VarKey::StabMargin) => 2,
        a if a >= 1000.0 => 0,
        a if a >= 100.0 => 1,
        a if a >= 1.0 || a == 0.0 => 2,
        a if a >= 0.01 => 3,
        _ => 5,
    };
    let s = num(v, decimals);
    // Digits grouped in threes, from 10 000 up.
    if v.abs() < 1e4 {
        return s;
    }
    let n = s.chars().count();
    s.chars()
        .enumerate()
        .flat_map(|(i, c)| {
            let gap = i > 0 && (n - i).is_multiple_of(3);
            gap.then_some('\u{a0}').into_iter().chain([c])
        })
        .collect()
}

/// Keys of each group to show, skipping the empty ones.
fn groups(app: &App) -> impl Iterator<Item = (VarGroup, Vec<VarKey>)> + '_ {
    ORDER.into_iter().filter_map(|g| {
        let keys: Vec<_> = g
            .vars()
            .iter()
            .copied()
            .filter(|&k| app.study.selection.contains(k))
            .collect();
        (!keys.is_empty()).then_some((g, keys))
    })
}

fn table(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    if app.study.selection.count() == 0 {
        return container(
            text("No hay variables elegidas. Márcalas en el panel de la derecha.")
                .size(BODY)
                .color(t.soft),
        )
        .center(Fill)
        .into();
    }

    let title = |label: String, action: Element<'static, Message>| {
        column![
            text(label)
                .size(SMALL)
                .font(SEMIBOLD)
                .wrapping(text::Wrapping::None),
            action,
        ]
        .spacing(2)
        .align_x(Horizontal::Right)
        .width(COLUMN)
        .clip(true)
    };
    let current = text("sin registrar").size(SMALL).color(t.soft);
    let heads = row![title("Actual".to_string(), current.into())].extend(
        app.study.trials.iter().enumerate().map(|(i, trial)| {
            let remove = button(text("Quitar").size(SMALL))
                .padding(0)
                .style(theme::text_button(t))
                .on_press(Message::RemoveTrial(i));
            title(trial.label.clone(), remove.into()).into()
        }),
    );

    let labels = groups(app).fold(column![], |c, (group, keys)| {
        c.push(
            container(text(group.title()).size(SMALL).font(SEMIBOLD))
                .align_bottom(GROUP)
                .padding([6, 0]),
        )
        .extend(keys.into_iter().map(|k| {
            let label = match unit(k).1 {
                "" => k.label().to_string(),
                u => format!("{} ({u})", k.label()),
            };
            container(text(label).size(SMALL).color(t.soft))
                .center_y(ROW)
                .into()
        }))
    });

    let snapshot = app.snapshot();
    let snapshots = std::iter::once(&snapshot).chain(app.study.trials.iter().map(|r| &r.snapshot));
    let columns = snapshots.enumerate().map(|(i, s)| {
        groups(app)
            .fold(column![], |c, (_, keys)| {
                c.push(space::vertical().height(GROUP))
                    .extend(keys.into_iter().map(|k| {
                        container(text(shown(k, s)).size(SMALL).font(MEDIUM).color(if i == 0 {
                            t.soft
                        } else {
                            t.ink
                        }))
                        .align_right(Fill)
                        .center_y(ROW)
                        .into()
                    }))
            })
            .width(COLUMN)
            .into()
    });

    let head = row![
        space::horizontal().width(LABELS),
        sideways(
            t,
            HEAD_SCROLL,
            Scrollbar::new().width(6).scroller_width(6),
            container(heads).padding([10, 0]).into()
        ),
    ]
    .padding([0, 24]);
    let body = row![
        labels.width(LABELS),
        sideways(t, BODY_SCROLL, Scrollbar::hidden(), row(columns).into()),
    ]
    .padding([0, 24]);
    column![
        head,
        divider(t),
        scrollable(body.width(Fill))
            .height(Fill)
            .style(theme::scroll_style(t)),
    ]
    .height(Fill)
    .into()
}

fn sideways<'a>(
    t: Tokens,
    id: &'static str,
    bar: Scrollbar,
    content: Element<'a, Message>,
) -> Element<'a, Message> {
    scrollable(content)
        .id(id)
        .direction(Direction::Horizontal(bar))
        .on_scroll(move |v: Viewport| Message::ScrollStudy(id, v.absolute_offset().x))
        .style(theme::scroll_style(t))
        .width(Fill)
        .into()
}

/// Bar that takes the place of the timeline.
pub fn record_bar(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let notice: Element<'_, Message> = match &app.notice {
        None => space::horizontal().into(),
        Some(Notice::Saved(path)) => text(format!("Guardado en {}", path.display()))
            .size(SMALL)
            .color(t.soft)
            .width(Fill)
            .into(),
        Some(Notice::Failed(e)) => text(format!("No se pudo guardar. {e}"))
            .size(SMALL)
            .width(Fill)
            .into(),
        Some(Notice::Removed(_, trial)) => row![
            text(format!("Quitaste «{}».", trial.label))
                .size(SMALL)
                .color(t.soft),
            button(text("Deshacer").size(SMALL).font(MEDIUM))
                .padding(0)
                .style(theme::text_button(t))
                .on_press(Message::UndoRemove),
        ]
        .spacing(8)
        .width(Fill)
        .into(),
    };
    row![
        text_input(&app.study.next_label(), &app.trial_name)
            .on_input(Message::NameTrial)
            .on_submit(Message::Record)
            .size(SMALL)
            .padding([9, 12])
            .width(220)
            .style(theme::input_style(t)),
        button(text("Registrar prueba").size(SMALL).font(MEDIUM))
            .padding([9, 16])
            .width(Shrink)
            .style(theme::primary_button(t))
            .on_press(Message::Record),
        notice,
    ]
    .spacing(12)
    .align_y(Center)
    .into()
}
