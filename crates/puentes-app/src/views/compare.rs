use iced::alignment::Horizontal;
use iced::widget::{canvas, column, container, row, text};
use iced::{Center, Element, Fill, FillPortion};
use puentes_core::TmdMode;

use crate::canvas::overlay::{Overlay, Swatch};
use crate::theme::{MEDIUM, SMALL};
use crate::widgets::{divider, headline, length, num};
use crate::{App, Message};

pub fn view(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    column![
        result(app),
        canvas(Overlay {
            tokens: t,
            batch: &app.batch,
            time: app.playback.time,
            cache: &app.overlay_cache,
        })
        .width(Fill)
        .height(Fill),
        divider(t),
        table(app),
        divider(t),
    ]
    .into()
}

fn result(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let of = |mode| app.batch.reductions(mode).map(|r| r.0);
    let tmd = of(TmdMode::Tmd).unwrap_or(0.0);
    let share = |v: f64| format!("{} %", num(v.abs(), 0));
    let word = |v: f64| if v >= 0.0 { "menos" } else { "más" };
    let Some(ns) = of(TmdMode::NsTmd) else {
        return headline(
            t,
            share(tmd),
            t.tmd,
            if tmd >= 0.0 {
                "menos movimiento con TMD"
            } else {
                "más movimiento con TMD"
            },
            format!(
                "El NS-TMD es inestable con estos valores. Lleva α por encima de {}.",
                num(app.structure.stability().limit, 2)
            ),
            true,
        );
    };
    let (best, other, color, claim, rival) = if ns >= tmd {
        (
            ns,
            tmd,
            t.accent,
            ["menos movimiento con NS-TMD", "más movimiento con NS-TMD"],
            "TMD",
        )
    } else {
        (
            tmd,
            ns,
            t.tmd,
            ["menos movimiento con TMD", "más movimiento con TMD"],
            "NS-TMD",
        )
    };
    headline(
        t,
        share(best),
        color,
        claim[usize::from(best < 0.0)],
        format!(
            "Con {rival} el puente se mueve {} {}. Todos reciben el mismo sismo.",
            share(other),
            word(other)
        ),
        false,
    )
}

/// Peaks of each mode. The stroke next to each name makes it the legend of the curves.
fn table(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let cell = |s: String, strong: bool| {
        text(s)
            .size(SMALL)
            .font(if strong { MEDIUM } else { crate::theme::SANS })
            .width(FillPortion(3))
            .align_x(Horizontal::Right)
    };
    let head = row![container("").width(FillPortion(4))]
        .extend(
            [
                "Movimiento",
                "Reducción",
                "Aceleración",
                "Reducción",
                "Masa",
            ]
            .map(|h| cell(h.to_string(), false).color(t.soft).into()),
        )
        .spacing(8);
    let rows = TmdMode::ALL.map(|mode| {
        let name = row![
            canvas(Swatch { tokens: t, mode }).width(30).height(14),
            text(mode.label()).size(SMALL).font(MEDIUM),
        ]
        .spacing(10)
        .align_y(Center)
        .width(FillPortion(4));
        let change = |v: Option<f64>| match v {
            Some(v) => format!("{} %", num(v, 1)),
            None => String::new(),
        };
        let reductions = app.batch.reductions(mode);
        let cells = match app.batch.trajectory(mode) {
            Some(run) => [
                length(run.max_xs),
                change(reductions.map(|r| r.0)),
                format!("{} m/s²", num(run.max_as, 2)),
                change(reductions.map(|r| r.1)),
                if mode == TmdMode::None {
                    String::new()
                } else {
                    length(run.max_xd)
                },
            ],
            None => ["Inestable", "", "", "", ""].map(String::from),
        };
        row![name]
            .extend(
                cells
                    .into_iter()
                    .enumerate()
                    .map(|(i, c)| cell(c, i % 2 == 1).into()),
            )
            .spacing(8)
            .align_y(Center)
            .into()
    });
    column![head]
        .extend(rows)
        .spacing(10)
        .padding([14, 24])
        .into()
}
