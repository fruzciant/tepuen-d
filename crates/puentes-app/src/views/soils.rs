use iced::widget::{canvas, column, row, space, text};
use iced::{Element, Fill};
use puentes_core::{SoilKind, TmdMode, calc_soil_wave, magnitude_to_amplitude};

use crate::canvas::particles::{Motion, Particles};
use crate::theme::{BODY, MEDIUM, SEMIBOLD};
use crate::widgets::{distance, divider, fact, headline, length, num};
use crate::{App, Message};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Love,
    Rayleigh,
}

/// Clay wavelengths across one column. Clay has the shortest waves, so it sets the scale.
const CLAY_WAVES: f64 = 3.0;

pub fn view(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    // The model is linear: the peaks of the open soil scale with the amplification of the others.
    let ground = app.batch.max_ground / app.amplification();
    let free = app.batch.none.max_xs / app.amplification();
    let controlled = app
        .batch
        .trajectory(app.mode)
        .filter(|_| app.mode != TmdMode::None)
        .map(|r| r.max_xs / app.amplification());

    let (loudest, factor) = [SoilKind::Sand, SoilKind::Clay]
        .map(|s| (s, app.amplification_of(s)))
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((SoilKind::Clay, 1.0));
    let tie = app.amplification_of(SoilKind::Clay) == app.amplification_of(SoilKind::Sand);
    let slower = SoilKind::Rock.meta().vs / loudest.meta().vs;

    let wave = |soil: SoilKind| {
        let w = calc_soil_wave(
            soil,
            app.f0,
            magnitude_to_amplitude(app.mw),
            Some(app.amplification_of(soil)),
        );
        match app.surface {
            Surface::Love => (w.v_love, w.lambda_love, w.amp_love),
            Surface::Rayleigh => (w.v_rayleigh, w.lambda_rayleigh, w.amp_rayleigh),
        }
    };
    let width_m = CLAY_WAVES * wave(SoilKind::Clay).1;
    let share = match app.surface {
        Surface::Love => 1.0,
        Surface::Rayleigh => 0.71,
    };

    let columns = SoilKind::ALL.map(|soil| {
        let (v, lambda, amplitude) = wave(soil);
        let factor = app.amplification_of(soil);
        let mut facts = column![
            fact(t, "Velocidad", format!("{} m/s", num(v, 0))),
            fact(t, "Longitud", distance(lambda)),
            fact(t, "Amplitud", length(amplitude)),
            divider(t),
            fact(t, "Suelo", format!("{} m/s²", num(ground * factor, 2))),
            fact(t, "Puente", length(free * factor)),
        ]
        .spacing(7);
        if let Some(c) = controlled {
            facts = facts.push(fact(
                t,
                match app.mode {
                    TmdMode::Tmd => "Con TMD",
                    _ => "Con NS-TMD",
                },
                length(c * factor),
            ));
        }
        column![
            row![
                text(soil.meta().short_label).size(BODY).font(SEMIBOLD),
                space::horizontal(),
                text(format!("×{}", num(factor, 2))).size(BODY).font(MEDIUM),
            ],
            canvas(Particles {
                tokens: t,
                motion: match app.surface {
                    Surface::Love => Motion::Shear,
                    Surface::Rayleigh => Motion::Roll,
                },
                waves: (width_m / lambda) as f32,
                amplitude: (7.0 * factor * share) as f32,
                cycles: app.cycles(),
                ground: t.soil(soil),
                width_m,
            })
            .width(Fill)
            .height(Fill),
            facts,
        ]
        .spacing(10)
        .width(Fill)
        .into()
    });

    column![
        headline(
            t,
            format!("×{}", num(factor, 1)),
            t.ink,
            match loudest {
                _ if tie => "más sacudida en arcilla y arena que en roca",
                SoilKind::Clay => "más sacudida en arcilla que en roca",
                _ => "más sacudida en arena que en roca",
            },
            format!(
                "{} En {} la onda avanza {} veces más despacio.",
                match app.surface {
                    Surface::Love =>
                        "Ondas de Love vistas desde arriba: el suelo se mueve de lado.",
                    Surface::Rayleigh => "Ondas de Rayleigh de perfil: el suelo gira en elipses.",
                },
                loudest.meta().short_label.to_lowercase(),
                num(slower, 0)
            ),
            false,
        ),
        row(columns).spacing(20).padding([8, 24]).height(Fill),
        space::vertical().height(8),
        divider(t),
    ]
    .into()
}
