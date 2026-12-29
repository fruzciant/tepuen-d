//! The bridge in elevation. The controlled bridge is drawn solid over the dashed outline of the
//! same bridge without a damper, both displaced on one shared scale.
use iced::widget::canvas::{self, Cache, Frame, Geometry, Path};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, mouse};
use puentes_core::{BatchComparison, SoilKind, TmdMode, sample_at};

use super::draw::{self, Label, dashed, line};
use crate::theme::{MEDIUM, Tokens, alpha};
use crate::widgets::{length, num};

pub struct BridgeScene<'a> {
    pub tokens: Tokens,
    pub batch: &'a BatchComparison,
    pub mode: TmdMode,
    pub soil: SoilKind,
    pub amplification: f64,
    pub time: f64,
    pub cache: &'a Cache,
}

struct Layout {
    w: f32,
    top: f32,
    deck: f32,
    floor: f32,
    left: f32,
    right: f32,
    towers: [f32; 2],
    /// Pixels per meter of displacement.
    scale: f64,
}

const CABLES: usize = 9;

impl BridgeScene<'_> {
    fn layout(&self, size: Size) -> Layout {
        let (w, h) = (size.width, size.height);
        let sway = 0.036 * w as f64 / self.batch.none.max_xs.max(1e-12);
        let mass = self
            .batch
            .trajectory(self.mode)
            .filter(|_| self.mode != TmdMode::None)
            .map_or(f64::INFINITY, |t| 0.125 * w as f64 / t.max_xd.max(1e-12));
        Layout {
            w,
            top: h * 0.13,
            deck: h * 0.52,
            floor: h * 0.83,
            left: w * 0.09,
            right: w * 0.91,
            towers: [w * 0.31, w * 0.69],
            scale: sway.min(mass),
        }
    }

    fn terrain(&self, frame: &mut Frame, l: &Layout) {
        let t = self.tokens;
        let h = frame.height();
        let bank = l.deck + 10.0;
        let ground = [
            Point::new(0.0, bank),
            Point::new(l.left + 8.0, bank),
            Point::new(l.left + l.w * 0.075, l.floor),
            Point::new(l.right - l.w * 0.075, l.floor),
            Point::new(l.right - 8.0, bank),
            Point::new(l.w, bank),
        ];
        let surface = |x: f32| {
            let i = ground.windows(2).position(|s| x <= s[1].x).unwrap_or(4);
            let (a, b) = (ground[i], ground[i + 1]);
            a.y + (b.y - a.y) * ((x - a.x) / (b.x - a.x)).clamp(0.0, 1.0)
        };
        let mut shape = ground.to_vec();
        shape.extend([Point::new(l.w, h), Point::new(0.0, h)]);
        frame.fill(&draw::polygon(&shape), t.soil(self.soil));

        // Each soil gets the conventional drafting symbol of its material.
        // All marks go in one path, which is far cheaper to paint than hundreds of small ones.
        let (dx, dy) = match self.soil {
            SoilKind::Rock => (34.0, 21.0),
            SoilKind::Clay | SoilKind::Sand => (19.0, 11.0),
        };
        let marks = Path::new(|b| {
            let mut y = bank + 14.0;
            let mut odd = false;
            while y < h {
                let mut x = if odd { dx * 0.5 } else { 0.0 } + 8.0;
                while x < l.w {
                    if y > surface(x) + 12.0 && y > surface(x + 14.0) + 12.0 {
                        match self.soil {
                            SoilKind::Rock => {
                                b.move_to(Point::new(x, y + 9.0));
                                b.line_to(Point::new(x + 10.0, y - 3.0));
                            }
                            SoilKind::Clay => {
                                b.move_to(Point::new(x, y));
                                b.line_to(Point::new(x + 10.0, y));
                            }
                            SoilKind::Sand => b.circle(Point::new(x, y), 1.1),
                        }
                    }
                    x += dx;
                }
                y += dy;
                odd = !odd;
            }
        });
        if self.soil == SoilKind::Sand {
            frame.fill(&marks, alpha(t.ink, 0.3));
        } else {
            frame.stroke(&marks, line(alpha(t.ink, 0.22), 1.0));
        }
        draw::polyline(frame, &ground, line(alpha(t.ink, 0.45), 1.5));
    }

    fn captions(&self, frame: &mut Frame, l: &Layout) {
        let t = self.tokens;
        let h = frame.height();
        let label = Label::new(t.ink);
        let base = h - 20.0;
        let soil = self.soil.meta().short_label;
        let soil = if self.soil == SoilKind::Rock {
            format!("{soil}, sin amplificación")
        } else {
            format!("{soil}, amplifica ×{}", num(self.amplification, 2))
        };
        let meters = draw::nice_below(110.0 / l.scale);
        let bar = (meters * l.scale) as f32;
        let x1 = l.w - 24.0;
        let plate = |frame: &mut Frame, x: f32, w: f32| {
            draw::rect(frame, x, base - 12.0, w, 24.0, t.soil(self.soil));
        };
        plate(frame, 16.0, soil.chars().count() as f32 * 7.4 + 12.0);
        label.draw(frame, Point::new(24.0, base), soil);
        plate(frame, x1 - bar - 170.0, bar + 178.0);
        let y = base;
        draw::segment(
            frame,
            Point::new(x1 - bar, y),
            Point::new(x1, y),
            line(t.ink, 1.5),
        );
        for x in [x1 - bar, x1] {
            draw::segment(
                frame,
                Point::new(x, y - 4.0),
                Point::new(x, y + 4.0),
                line(t.ink, 1.5),
            );
        }
        label.right().draw(
            frame,
            Point::new(x1 - bar - 10.0, y),
            format!(
                "Escala del movimiento {}",
                length(meters).replace(",00", "").replace(",0", "")
            ),
        );

        // Legend, only when there are two bridges to tell apart.
        if self.mode != TmdMode::None {
            let mut y = 24.0;
            if self.batch.trajectory(self.mode).is_some() {
                let c = t.mode(self.mode);
                draw::segment(
                    frame,
                    Point::new(24.0, y),
                    Point::new(52.0, y),
                    line(c, 4.0),
                );
                Label::new(t.ink).draw(
                    frame,
                    Point::new(62.0, y),
                    format!("Con {}", self.mode.label()),
                );
                y += 22.0;
            }
            draw::segment(
                frame,
                Point::new(24.0, y),
                Point::new(52.0, y),
                dashed(t.none, 1.5),
            );
            Label::new(t.ink).draw(frame, Point::new(62.0, y), "Sin control");
        }
    }

    /// Outline of a tower. The foundation stays put, everything above the deck follows it.
    fn tower(l: &Layout, x: f32, dx: f32) -> Path {
        let profile = |y: f32| {
            let f = ((l.floor - y) / (l.floor - l.deck)).clamp(0.0, 1.0);
            x + dx * f * f * (3.0 - 2.0 * f)
        };
        let half = |y: f32| 3.0 + 4.5 * (y - l.top) / (l.floor - l.top);
        let ys = (0..=24).map(|i| l.top + (l.floor - l.top) * i as f32 / 24.0);
        let mut points: Vec<_> = ys
            .clone()
            .map(|y| Point::new(profile(y) - half(y), y))
            .collect();
        points.extend(ys.rev().map(|y| Point::new(profile(y) + half(y), y)));
        draw::polygon(&points)
    }

    fn cables(l: &Layout, dx: f32, mut each: impl FnMut(Point, Point)) {
        for (i, &x) in l.towers.iter().enumerate() {
            let (back, main) = (l.w * 0.205, l.w * 0.178);
            let reach = if i == 0 { [-back, main] } else { [-main, back] };
            for r in reach {
                for c in 1..=CABLES {
                    let f = c as f32 / CABLES as f32;
                    let y = l.top + 6.0 + (1.0 - f) * (l.deck - l.top) * 0.34;
                    each(Point::new(x + dx, y), Point::new(x + dx + r * f, l.deck));
                }
            }
        }
    }

    fn ghost(&self, frame: &mut Frame, l: &Layout, dx: f32) {
        let c = self.tokens.none;
        for x in l.towers {
            frame.stroke(&Self::tower(l, x, dx), dashed(c, 1.5));
        }
        let mut outer = 0;
        Self::cables(l, dx, |a, b| {
            outer += 1;
            if outer % CABLES == 0 {
                draw::segment(frame, a, b, dashed(alpha(c, 0.8), 1.0));
            }
        });
        for y in [l.deck, l.deck + 8.0] {
            draw::segment(
                frame,
                Point::new(l.left + dx, y),
                Point::new(l.right + dx, y),
                dashed(c, 1.5),
            );
        }
    }

    fn solid(&self, frame: &mut Frame, l: &Layout, dx: f32, color: Color) {
        let cables = Path::new(|p| {
            Self::cables(l, dx, |a, b| {
                p.move_to(a);
                p.line_to(b);
            });
        });
        frame.stroke(&cables, line(alpha(color, 0.6), 1.1));
        for x in l.towers {
            frame.fill(&Self::tower(l, x, dx), color);
        }
        draw::rect(frame, l.left + dx, l.deck, l.right - l.left, 8.0, color);
    }

    fn damper(&self, frame: &mut Frame, l: &Layout, dx: f32, mass_dx: f32, color: Color) {
        let t = self.tokens;
        let (cx, y) = (l.w * 0.5, l.deck + 34.0);
        let reach = l.w * 0.165;
        let (a, b) = (cx - reach + dx, cx + reach + dx);
        let half = (l.w * 0.026).max(22.0);
        let m = cx + mass_dx;
        let ink = line(t.ink, 1.5);
        for x in [a, b] {
            draw::segment(
                frame,
                Point::new(x, l.deck + 8.0),
                Point::new(x, y + 12.0),
                line(t.ink, 2.0),
            );
        }
        draw::spring(frame, a, m - half, y, ink);
        draw::dashpot(frame, b, m + half, y, ink);
        draw::rect(frame, m - half, y - 12.0, half * 2.0, 24.0, color);
        Label::new(t.on_accent)
            .center()
            .font(MEDIUM)
            .draw(frame, Point::new(m, y), "masa");
    }
}

impl<M> canvas::Program<M> for BridgeScene<'_> {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let l = self.layout(bounds.size());
        let still = self.cache.draw(renderer, bounds.size(), |frame| {
            self.terrain(frame, &l);
            self.captions(frame, &l);
        });

        let live = draw::live(renderer, bounds.size(), |frame| {
            let px = |series: &[f64]| (sample_at(series, self.time) * l.scale) as f32;
            let free = px(&self.batch.none.xs);
            match self.batch.trajectory(self.mode) {
                Some(run) if self.mode != TmdMode::None => {
                    let color = self.tokens.mode(self.mode);
                    let dx = px(&run.xs);
                    self.ghost(frame, &l, free);
                    self.solid(frame, &l, dx, color);
                    self.damper(frame, &l, dx, px(&run.xd), color);
                }
                Some(_) => self.solid(frame, &l, free, self.tokens.none),
                None => self.ghost(frame, &l, free),
            }
        });
        vec![still, live]
    }
}
