use iced::widget::{canvas, column};
use iced::{Element, Fill, FillPortion};
use puentes_core::TmdMode;

use crate::canvas::bridge::BridgeScene;
use crate::canvas::traces::Traces;
use crate::widgets::{divider, headline, length, num};
use crate::{App, Message};

pub fn view(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    column![
        result(app),
        canvas(BridgeScene {
            tokens: t,
            batch: &app.batch,
            mode: app.mode,
            soil: app.soil,
            amplification: app.amplification(),
            time: app.playback.time,
            cache: &app.scene_cache,
        })
        .width(Fill)
        .height(FillPortion(5)),
        divider(t),
        canvas(Traces {
            tokens: t,
            batch: &app.batch,
            mode: app.mode,
            time: app.playback.time,
            cache: &app.trace_cache,
        })
        .width(Fill)
        .height(FillPortion(3)),
        divider(t),
    ]
    .into()
}

/// The answer the study is after, before any chart.
fn result(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let free = length(app.batch.none.max_xs);
    let (figure, claim, detail) = match (
        app.batch.trajectory(app.mode),
        app.batch.reductions(app.mode),
    ) {
        (Some(run), Some((dx, da))) => (
            format!("{} %", num(dx.abs(), 0)),
            if dx >= 0.0 {
                "menos movimiento"
            } else {
                "más movimiento"
            },
            format!(
                "Con {} el puente se desplaza {} en lugar de {}. Su aceleración {} {} %.",
                app.mode.label(),
                length(run.max_xs),
                free,
                if da >= 0.0 { "baja" } else { "sube" },
                num(da.abs(), 0),
            ),
        ),
        _ if app.mode == TmdMode::None => (
            free,
            "de desplazamiento máximo",
            "Así responde el puente sin amortiguador. Elige un control para compararlo."
                .to_string(),
        ),
        _ => (
            "Inestable".to_string(),
            "",
            format!(
                "La rigidez negativa es demasiado fuerte. Lleva α por encima de {}.",
                num(app.structure.stability().limit, 2)
            ),
        ),
    };
    let unstable = app.batch.trajectory(app.mode).is_none();
    let color = if app.mode == TmdMode::None || unstable {
        t.ink
    } else {
        t.mode(app.mode)
    };
    headline(t, figure, color, claim, detail, unstable)
}
