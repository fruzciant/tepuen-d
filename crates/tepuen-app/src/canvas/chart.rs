//! Plain charts of the wave relations: a curve with the current value marked on it.
use std::f64::consts::TAU;

use iced::widget::canvas::{self, Geometry, Path};
use iced::{Point, Rectangle, Renderer, Theme, mouse};

use super::draw::{self, Label, dashed, line};
use crate::theme::{MEDIUM, Tokens, alpha};
use crate::widgets::num;

pub struct Curve {
    pub tokens: Tokens,
    pub f: Box<dyn Fn(f64) -> f64>,
    pub x_range: (f64, f64),
    pub y_max: f64,
    pub x_ticks: Vec<f64>,
    pub x_name: &'static str,
    pub y_name: &'static str,
    pub y_decimals: usize,
    pub at: f64,
    pub value: String,
}

impl<M> canvas::Program<M> for Curve {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let t = self.tokens;
        let live = draw::live(renderer, bounds.size(), |frame| {
            let (left, top) = (48.0, 30.0);
            let (right, bottom) = (bounds.width - 16.0, bounds.height - 44.0);
            let (x0, x1) = self.x_range;
            let px = |x: f64| left + (right - left) * ((x - x0) / (x1 - x0)) as f32;
            let py = |y: f64| bottom - (bottom - top) * (y / self.y_max) as f32;

            let step = draw::nice_below(self.y_max / 2.5);
            let mut y = 0.0;
            while y <= self.y_max * 1.001 {
                draw::segment(
                    frame,
                    Point::new(left, py(y)),
                    Point::new(right, py(y)),
                    line(t.line, 1.0),
                );
                Label::new(t.soft).right().draw(
                    frame,
                    Point::new(left - 8.0, py(y)),
                    num(y, self.y_decimals),
                );
                y += step;
            }
            for &x in &self.x_ticks {
                Label::new(t.soft).center().draw(
                    frame,
                    Point::new(px(x), bottom + 14.0),
                    num(x, 0),
                );
            }
            Label::new(t.ink).draw(frame, Point::new(0.0, 10.0), self.y_name);
            Label::new(t.ink)
                .right()
                .draw(frame, Point::new(right, bottom + 33.0), self.x_name);

            let points: Vec<_> = (0..=160)
                .map(|i| x0 + (x1 - x0) * i as f64 / 160.0)
                .map(|x| Point::new(px(x), py((self.f)(x))))
                .collect();
            draw::polyline(frame, &points, line(t.ink, 2.0));

            let p = Point::new(px(self.at), py((self.f)(self.at)));
            for q in [Point::new(p.x, bottom), Point::new(left, p.y)] {
                draw::segment(frame, p, q, dashed(t.soft, 1.2));
            }
            frame.fill(&Path::circle(p, 7.0), t.stage);
            frame.fill(&Path::circle(p, 5.0), t.ink);
            let label = Label::new(t.ink).font(MEDIUM);
            let label = if p.x > right - 110.0 {
                label.right()
            } else {
                label
            };
            let shift = if p.x > right - 110.0 { 0.0 } else { 8.0 };
            label.draw(
                frame,
                Point::new(p.x + shift, (p.y - 16.0).max(top - 6.0)),
                self.value.clone(),
            );
        });
        vec![live]
    }
}

/// Phase portrait of one particle. Displacement and velocity are drawn relative to their peaks,
/// which is why a harmonic motion becomes a circle.
pub struct Phase {
    pub tokens: Tokens,
    pub cycles: f64,
}

impl<M> canvas::Program<M> for Phase {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let t = self.tokens;
        let live = draw::live(renderer, bounds.size(), |frame| {
            let c = Point::new(bounds.width / 2.0, bounds.height / 2.0 + 8.0);
            let r = (bounds.height / 2.0 - 30.0).min(bounds.width / 2.0 - 110.0);
            for (a, b) in [
                (
                    Point::new(c.x - r - 14.0, c.y),
                    Point::new(c.x + r + 14.0, c.y),
                ),
                (
                    Point::new(c.x, c.y - r - 14.0),
                    Point::new(c.x, c.y + r + 14.0),
                ),
            ] {
                draw::segment(frame, a, b, line(t.control, 1.0));
            }
            let ink = Label::new(t.ink);
            ink.draw(frame, Point::new(c.x + r + 20.0, c.y), "Desplazamiento");
            ink.center()
                .draw(frame, Point::new(c.x, c.y - r - 24.0), "Velocidad");
            frame.stroke(&Path::circle(c, r), line(alpha(t.ink, 0.6), 2.0));

            let phase = -TAU * self.cycles.fract();
            let p = Point::new(c.x + r * phase.sin() as f32, c.y + r * phase.cos() as f32);
            for q in [Point::new(p.x, c.y), Point::new(c.x, p.y)] {
                draw::segment(frame, p, q, dashed(t.soft, 1.2));
            }
            frame.fill(&Path::circle(p, 7.0), t.stage);
            frame.fill(&Path::circle(p, 5.0), t.ink);
        });
        vec![live]
    }
}
