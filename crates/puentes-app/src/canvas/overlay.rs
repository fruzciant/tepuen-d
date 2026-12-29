//! The three responses on the same axes, displacement above and acceleration below.
use iced::widget::canvas::{self, Action, Cache, Event, Geometry, Path, Stroke};
use iced::{Point, Rectangle, Renderer, Size, Theme, mouse};
use puentes_core::{BATCH_DURATION_S, BatchComparison, BatchTrajectory, TmdMode, sample_at};

use super::draw::{self, Label, dashed, line};
use super::traces::{Scrub, scrub, scrub_cursor};
use crate::Message;
use crate::theme::{MEDIUM, Tokens, alpha};
use crate::widgets::{length_unit, num};

const LEFT: f32 = 72.0;
const RIGHT: f32 = 24.0;
const AXIS: f32 = 26.0;
const TITLE: f32 = 26.0;

pub struct Overlay<'a> {
    pub tokens: Tokens,
    pub batch: &'a BatchComparison,
    pub time: f64,
    pub cache: &'a Cache,
}

/// Stroke of each mode. Dash, width and color all differ, so none carries the meaning alone.
pub fn stroke(t: Tokens, mode: TmdMode) -> Stroke<'static> {
    match mode {
        TmdMode::None => dashed(t.none, 1.4),
        TmdMode::Tmd => line(t.tmd, 1.6),
        TmdMode::NsTmd => line(t.accent, 2.8),
    }
}

struct Panel {
    title: &'static str,
    max: f64,
    factor: f64,
    unit: &'static str,
    series: fn(&BatchTrajectory) -> &[f64],
}

impl Overlay<'_> {
    fn panels(&self) -> [Panel; 2] {
        let peak = |pick: fn(&BatchTrajectory) -> f64| {
            TmdMode::ALL
                .into_iter()
                .filter_map(|m| self.batch.trajectory(m))
                .map(pick)
                .fold(1e-12, f64::max)
        };
        let dx = peak(|r| r.max_xs);
        let (factor, unit) = length_unit(dx);
        [
            Panel {
                title: "Movimiento del puente",
                max: dx,
                factor,
                unit,
                series: |r| &r.xs,
            },
            Panel {
                title: "Aceleración del puente",
                max: peak(|r| r.max_as),
                factor: 1.0,
                unit: "m/s²",
                series: |r| &r.a_abs,
            },
        ]
    }
}

struct Area {
    w: f32,
    /// Height of one panel, title included.
    h: f32,
}

impl Area {
    fn new(size: Size) -> Self {
        Self {
            w: (size.width - LEFT - RIGHT).max(10.0),
            h: ((size.height - AXIS) / 2.0).max(40.0),
        }
    }

    fn point(&self, panel: usize, t: f64, v: f64) -> Point {
        let half = (self.h - TITLE) / 2.0;
        Point::new(
            LEFT + self.w * (t / BATCH_DURATION_S) as f32,
            self.h * panel as f32 + TITLE + half - v as f32 * half * 0.94,
        )
    }
}

impl canvas::Program<Message> for Overlay<'_> {
    type State = Scrub;

    fn update(
        &self,
        state: &mut Scrub,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        scrub(state, event, bounds, cursor, (LEFT, RIGHT))
    }

    fn mouse_interaction(
        &self,
        state: &Scrub,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        scrub_cursor(state, bounds, cursor, LEFT)
    }

    fn draw(
        &self,
        _: &Scrub,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let t = self.tokens;
        let size = bounds.size();
        let area = Area::new(size);
        let bottom = area.h * 2.0;
        let still = self.cache.draw(renderer, size, |frame| {
            for s in (0..=BATCH_DURATION_S as usize).step_by(2) {
                let x = area.point(0, s as f64, 0.0).x;
                for panel in 0..2 {
                    let top = area.h * panel as f32;
                    draw::segment(
                        frame,
                        Point::new(x, top + TITLE),
                        Point::new(x, top + area.h),
                        line(alpha(t.line, 0.6), 1.0),
                    );
                }
                Label::new(t.soft).center().draw(
                    frame,
                    Point::new(x, bottom + 13.0),
                    format!("{s} s"),
                );
            }
            for (i, panel) in self.panels().iter().enumerate() {
                Label::new(t.ink).font(MEDIUM).draw(
                    frame,
                    Point::new(24.0, area.h * i as f32 + 14.0),
                    format!("{} ({})", panel.title, panel.unit),
                );
                let step = draw::nice_below(panel.max * panel.factor);
                let decimals = (-step.log10().floor()).max(0.0) as usize;
                for tick in [-step, 0.0, step] {
                    let y = area.point(i, 0.0, tick / panel.factor / panel.max).y;
                    draw::segment(
                        frame,
                        Point::new(LEFT, y),
                        Point::new(LEFT + area.w, y),
                        line(t.line, 1.0),
                    );
                    Label::new(t.soft).right().draw(
                        frame,
                        Point::new(LEFT - 10.0, y),
                        num(tick, decimals),
                    );
                }
                for mode in TmdMode::ALL {
                    let Some(run) = self.batch.trajectory(mode) else {
                        continue;
                    };
                    let series = (panel.series)(run);
                    let n = (area.w / 2.5) as usize;
                    let points: Vec<_> = (0..=n)
                        .map(|j| j as f64 / n as f64 * BATCH_DURATION_S)
                        .map(|s| area.point(i, s, sample_at(series, s) / panel.max))
                        .collect();
                    draw::polyline(frame, &points, stroke(t, mode));
                }
            }
        });

        let live = draw::live(renderer, size, |frame| {
            let x = area.point(0, self.time, 0.0).x;
            for i in 0..2 {
                let top = area.h * i as f32;
                draw::segment(
                    frame,
                    Point::new(x, top + TITLE),
                    Point::new(x, top + area.h),
                    line(t.ink, 1.0),
                );
            }
            for (i, panel) in self.panels().iter().enumerate() {
                for mode in TmdMode::ALL {
                    if let Some(run) = self.batch.trajectory(mode) {
                        let v = sample_at((panel.series)(run), self.time) / panel.max;
                        let p = area.point(i, self.time, v);
                        frame.fill(&Path::circle(p, 6.0), t.stage);
                        frame.fill(&Path::circle(p, 4.0), t.mode(mode));
                    }
                }
            }
        });
        vec![still, live]
    }
}

/// Sample of the stroke of a mode, for the table that doubles as legend.
pub struct Swatch {
    pub tokens: Tokens,
    pub mode: TmdMode,
}

impl<M> canvas::Program<M> for Swatch {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let y = bounds.height / 2.0;
        draw::segment(
            &mut frame,
            Point::new(2.0, y),
            Point::new(bounds.width - 2.0, y),
            stroke(self.tokens, self.mode),
        );
        vec![frame.into_geometry()]
    }
}
