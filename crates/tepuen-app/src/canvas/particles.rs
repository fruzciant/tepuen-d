//! The ground as a grid of particles moved by a wave, so the four kinds of wave can be told apart
//! by how each particle moves and not by the shape of a curve.
use std::f32::consts::TAU;

use iced::widget::canvas::{self, Geometry, Path};
use iced::{Color, Point, Rectangle, Renderer, Theme, Vector, mouse};

use super::draw::{self, line};
use crate::theme::{Tokens, alpha};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    /// Along the direction of travel.
    Push,
    /// Across the direction of travel. Also a Love wave seen from above.
    Shear,
    /// Rayleigh wave in profile, with the surface at the top.
    Roll,
}

pub struct Particles {
    pub tokens: Tokens,
    pub motion: Motion,
    /// How many wavelengths fit in the width.
    pub waves: f32,
    /// Displacement at the surface, in pixels.
    pub amplitude: f32,
    /// Cycles elapsed.
    pub cycles: f64,
    pub ground: Color,
    /// What the full width measures, in meters.
    pub width_m: f64,
}

const STEP: f32 = 15.0;

impl Particles {
    /// Displacement of the particle at rest at `x`, `z` pixels below the surface.
    fn offset(&self, x: f32, z: f32, k: f32, cycles: f32) -> Vector {
        let phase = k * x - TAU * cycles;
        let a = self.amplitude;
        match self.motion {
            Motion::Push => Vector::new(a * phase.sin(), 0.0),
            Motion::Shear => Vector::new(0.0, a * phase.sin()),
            Motion::Roll => {
                // Rayleigh eigenfunctions of a half-space with Poisson ratio 1/4, scaled so the
                // vertical motion is 1 at the surface.
                let (p, s) = ((-0.8475 * k * z).exp(), (-0.3933 * k * z).exp());
                let along = (p - 0.5773 * s) / 0.6204;
                let up = (1.4679 * s - 0.8475 * p) / 0.6204;
                Vector::new(a * along * phase.sin(), -a * up * phase.cos())
            }
        }
    }
}

impl<M> canvas::Program<M> for Particles {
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
        let size = bounds.size();
        let (w, h) = (size.width, size.height);
        let live = draw::live(renderer, size, |frame| {
            let k = TAU * self.waves / w;
            let cycles = self.cycles.fract() as f32;
            let surface = if self.motion == Motion::Roll {
                30.0
            } else {
                0.0
            };
            let at = |x: f32, z: f32, c: f32| Point::new(x, surface + z) + self.offset(x, z, k, c);

            if self.motion == Motion::Roll {
                let mut ground: Vec<_> = (-4..=(w / 4.0) as i32 + 8)
                    .map(|i| at(i as f32 * 4.0, 0.0, cycles))
                    .collect();
                let top = ground.clone();
                ground.extend([Point::new(w + 40.0, h), Point::new(-40.0, h)]);
                frame.fill(&draw::polygon(&ground), self.ground);
                draw::polyline(frame, &top, line(alpha(t.ink, 0.6), 1.5));
            } else {
                draw::rect(frame, 0.0, 0.0, w, h, self.ground);
            }

            let scale = draw::ScaleBar::new(size, w as f64 / self.width_m, w * 0.3);
            let first = if self.motion == Motion::Roll { 1 } else { -2 };
            let rows = ((h - surface) / STEP) as i32 + 2;
            let columns = (w / STEP) as i32 + 2;
            let dots = Path::new(|b| {
                for row in first..=rows {
                    for column in -2..=columns {
                        let p = at((column as f32 + 0.5) * STEP, row as f32 * STEP, cycles);
                        if !scale.plate.contains(p) {
                            b.circle(p, 1.7);
                        }
                    }
                }
            });
            frame.fill(&dots, alpha(t.ink, 0.55));

            // One particle to follow, with the path it repeats. The wave travels, the ground does not.
            let x = ((w * 0.5 / STEP).floor() + 0.5) * STEP;
            let z = if self.motion == Motion::Roll {
                0.0
            } else {
                (h * 0.5 / STEP).round() * STEP
            };
            let path: Vec<_> = (0..=40).map(|i| at(x, z, i as f32 / 40.0)).collect();
            draw::polyline(frame, &path, line(t.ink, 1.5));
            let tracer = at(x, z, cycles);
            frame.fill(&Path::circle(tracer, 7.0), self.ground);
            frame.fill(&Path::circle(tracer, 5.0), t.ink);

            scale.draw(frame, t.ink);
        });
        vec![live]
    }
}
