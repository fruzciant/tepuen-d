//! Drawing primitives shared by every canvas.
use iced::alignment::{Horizontal, Vertical};
use iced::widget::canvas::{
    Cache, Frame, Geometry, LineCap, LineDash, LineJoin, Path, Stroke, Text,
};
use iced::{Color, Font, Point, Rectangle, Renderer, Size};

use crate::theme::{SANS, SMALL};
use crate::widgets::num;

/// Draws content that changes on every tick.
///
/// The software renderer repaints the bounds of each path separately, forgetting the stroke width,
/// which leaves trails and paints the same area several times. A fresh cache counts as one block.
pub fn live(renderer: &Renderer, size: Size, draw: impl FnOnce(&mut Frame)) -> Geometry {
    if matches!(renderer, Renderer::Secondary(_)) {
        return Cache::new().draw(renderer, size, draw);
    }
    let mut frame = Frame::new(renderer, size);
    draw(&mut frame);
    frame.into_geometry()
}

pub fn line(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default()
        .with_color(color)
        .with_width(width)
        .with_line_cap(LineCap::Round)
        .with_line_join(LineJoin::Round)
}

pub fn dashed(color: Color, width: f32) -> Stroke<'static> {
    Stroke {
        line_dash: LineDash {
            segments: &[6.0, 5.0],
            offset: 0,
        },
        line_cap: LineCap::Butt,
        ..line(color, width)
    }
}

pub fn segment(frame: &mut Frame, a: Point, b: Point, stroke: Stroke<'static>) {
    frame.stroke(&Path::line(a, b), stroke);
}

pub fn rect(frame: &mut Frame, x: f32, y: f32, w: f32, h: f32, color: Color) {
    frame.fill_rectangle(Point::new(x, y), Size::new(w, h), color);
}

pub fn polyline(frame: &mut Frame, points: &[Point], stroke: Stroke<'static>) {
    let Some((first, rest)) = points.split_first() else {
        return;
    };
    if rest.is_empty() {
        return;
    }
    let path = Path::new(|b| {
        b.move_to(*first);
        rest.iter().for_each(|p| b.line_to(*p));
    });
    // Rounding hundreds of joints that nobody can see is most of the cost of a dense curve.
    let line_join = if points.len() > 100 {
        LineJoin::Bevel
    } else {
        stroke.line_join
    };
    frame.stroke(
        &path,
        Stroke {
            line_join,
            ..stroke
        },
    );
}

pub fn polygon(points: &[Point]) -> Path {
    Path::new(|b| {
        if let Some((first, rest)) = points.split_first() {
            b.move_to(*first);
            rest.iter().for_each(|p| b.line_to(*p));
            b.close();
        }
    })
}

#[derive(Clone, Copy)]
pub struct Label {
    pub color: Color,
    pub size: f32,
    pub font: Font,
    pub x: Horizontal,
    pub y: Vertical,
}

impl Label {
    pub fn new(color: Color) -> Self {
        Self {
            color,
            size: SMALL,
            font: SANS,
            x: Horizontal::Left,
            y: Vertical::Center,
        }
    }

    pub fn font(self, font: Font) -> Self {
        Self { font, ..self }
    }

    pub fn center(self) -> Self {
        Self {
            x: Horizontal::Center,
            ..self
        }
    }

    pub fn right(self) -> Self {
        Self {
            x: Horizontal::Right,
            ..self
        }
    }

    pub fn draw(self, frame: &mut Frame, at: Point, content: impl Into<String>) {
        frame.fill_text(Text {
            content: content.into(),
            position: at,
            color: self.color,
            size: self.size.into(),
            font: self.font,
            align_x: self.x.into(),
            align_y: self.y,
            ..Text::default()
        });
    }
}

/// Zigzag spring between two points on the same height.
pub fn spring(frame: &mut Frame, x0: f32, x1: f32, y: f32, stroke: Stroke<'static>) {
    const COILS: usize = 9;
    let lead = 6.0_f32.min((x1 - x0).abs() * 0.2) * (x1 - x0).signum();
    let (a, b) = (x0 + lead, x1 - lead);
    let mut points = vec![Point::new(x0, y), Point::new(a, y)];
    points.extend((0..COILS * 2).map(|i| {
        let f = (i as f32 + 0.5) / (COILS * 2) as f32;
        Point::new(a + (b - a) * f, y + if i % 2 == 0 { -6.0 } else { 6.0 })
    }));
    points.extend([Point::new(b, y), Point::new(x1, y)]);
    polyline(frame, &points, stroke);
}

/// Viscous damper: a cup fixed at `x0` and a piston attached at `x1`.
pub fn dashpot(frame: &mut Frame, x0: f32, x1: f32, y: f32, stroke: Stroke<'static>) {
    let mid = 0.5 * (x0 + x1);
    let half = 14.0_f32.min((x1 - x0).abs() * 0.25) * (x1 - x0).signum();
    segment(frame, Point::new(x0, y), Point::new(mid - half, y), stroke);
    polyline(
        frame,
        &[
            Point::new(mid + half, y - 7.0),
            Point::new(mid - half, y - 7.0),
            Point::new(mid - half, y + 7.0),
            Point::new(mid + half, y + 7.0),
        ],
        stroke,
    );
    segment(
        frame,
        Point::new(mid, y - 5.0),
        Point::new(mid, y + 5.0),
        stroke,
    );
    segment(frame, Point::new(mid, y), Point::new(x1, y), stroke);
}

/// Largest 1, 2 or 5 times a power of ten that is not above `v`.
pub fn nice_below(v: f64) -> f64 {
    let base = 10f64.powf(v.log10().floor());
    [5.0, 2.0, 1.0]
        .into_iter()
        .map(|m| m * base)
        .find(|n| *n <= v)
        .unwrap_or(base)
}

/// Horizontal scale bar in the bottom right corner.
pub struct ScaleBar {
    text: String,
    bar: f32,
    /// Area to keep clear so the bar can be read.
    pub plate: Rectangle,
}

impl ScaleBar {
    pub fn new(size: Size, px_per_m: f64, max_px: f32) -> Self {
        let meters = nice_below(max_px as f64 / px_per_m);
        let bar = (meters * px_per_m) as f32;
        let text = if meters >= 1e3 {
            format!("{} km", num(meters / 1e3, 0))
        } else if meters >= 1.0 {
            format!("{} m", num(meters, 0))
        } else {
            format!("{} cm", num(meters * 1e2, 0))
        };
        let width = bar + text.chars().count() as f32 * 7.6 + 32.0;
        let plate = Rectangle::new(
            Point::new(size.width - width, size.height - 32.0),
            Size::new(width, 32.0),
        );
        Self { text, bar, plate }
    }

    pub fn draw(self, frame: &mut Frame, ink: Color) {
        let (x1, y) = (frame.width() - 12.0, self.plate.center_y());
        let x0 = x1 - self.bar;
        segment(frame, Point::new(x0, y), Point::new(x1, y), line(ink, 1.5));
        for x in [x0, x1] {
            segment(
                frame,
                Point::new(x, y - 4.0),
                Point::new(x, y + 4.0),
                line(ink, 1.5),
            );
        }
        Label::new(ink)
            .right()
            .draw(frame, Point::new(x0 - 8.0, y), self.text);
    }
}
