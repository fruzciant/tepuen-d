use iced::alignment;
use iced::widget::canvas::{Frame, LineCap, LineDash, Path, Stroke, Text, stroke};
use iced::{Color, Font, Point, Size};

use crate::theme::{UiPalette, with_alpha};

pub const MONO: Font = Font::MONOSPACE;

#[derive(Debug, Clone, Copy)]
pub struct PlotArea {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl PlotArea {
    pub fn inset(size: Size, left: f32, right: f32, top: f32, bottom: f32) -> Self {
        let w = (size.width - left - right).max(20.0);
        let h = (size.height - top - bottom).max(20.0);
        Self { x: left, y: top, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn mid_y(&self) -> f32 {
        self.y + self.h * 0.5
    }

    pub fn map_x(&self, frac: f32) -> f32 {
        self.x + frac.clamp(0.0, 1.0) * self.w
    }

    pub fn map_y_sym(&self, norm: f32) -> f32 {
        self.mid_y() - norm.clamp(-1.05, 1.05) * (self.h * 0.45)
    }

    pub fn map_y_01(&self, frac: f32) -> f32 {
        self.bottom() - frac.clamp(0.0, 1.0) * self.h
    }
}

pub fn solid_stroke(color: Color, width: f32) -> Stroke<'static> {
    Stroke {
        width,
        style: stroke::Style::Solid(color),
        line_cap: LineCap::Round,
        ..Stroke::default()
    }
}

pub fn dashed_stroke(color: Color, width: f32) -> Stroke<'static> {
    Stroke {
        width,
        style: stroke::Style::Solid(color),
        line_cap: LineCap::Round,
        line_dash: LineDash {
            segments: &[5.0, 4.0],
            offset: 0,
        },
        ..Stroke::default()
    }
}

pub fn draw_canvas_bg(frame: &mut Frame, p: UiPalette) {
    let rect = Path::rectangle(Point::ORIGIN, frame.size());
    frame.fill(&rect, p.canvas_bg);
}

pub fn draw_plot_frame(frame: &mut Frame, area: PlotArea, p: UiPalette, nx: usize, ny_sym: bool) {
    let bg = Path::rectangle(Point::new(area.x, area.y), Size::new(area.w, area.h));
    frame.fill(&bg, p.canvas_bg);

    // Vertical grid
    for i in 1..nx {
        let px = area.x + (i as f32 / nx as f32) * area.w;
        let line = Path::line(Point::new(px, area.y), Point::new(px, area.bottom()));
        frame.stroke(&line, solid_stroke(p.grid, 0.8));
    }

    // Horizontal grid
    if ny_sym {
        for &fv in &[-1.0_f32, -0.5, 0.5, 1.0] {
            let py = area.map_y_sym(fv);
            let line = Path::line(Point::new(area.x, py), Point::new(area.right(), py));
            frame.stroke(&line, solid_stroke(p.grid, 0.8));
        }
        let zero = Path::line(
            Point::new(area.x, area.mid_y()),
            Point::new(area.right(), area.mid_y()),
        );
        frame.stroke(&zero, solid_stroke(with_alpha(p.border_strong, 0.65), 1.0));
    } else {
        for i in 1..4 {
            let py = area.y + (i as f32 / 4.0) * area.h;
            let line = Path::line(Point::new(area.x, py), Point::new(area.right(), py));
            frame.stroke(&line, solid_stroke(p.grid, 0.8));
        }
    }

    // Outer frame border
    let border = Path::rectangle(Point::new(area.x, area.y), Size::new(area.w, area.h));
    frame.stroke(&border, solid_stroke(p.border, 1.0));
}

pub fn draw_text_left(frame: &mut Frame, pos: Point, content: impl Into<String>, color: Color, size: f32) {
    frame.fill_text(Text {
        content: content.into(),
        position: pos,
        color,
        size: size.into(),
        font: MONO,
        align_x: alignment::Horizontal::Left.into(),
        align_y: alignment::Vertical::Top,
        ..Text::default()
    });
}

pub fn draw_text_right(frame: &mut Frame, pos: Point, content: impl Into<String>, color: Color, size: f32) {
    frame.fill_text(Text {
        content: content.into(),
        position: pos,
        color,
        size: size.into(),
        font: MONO,
        align_x: alignment::Horizontal::Right.into(),
        align_y: alignment::Vertical::Center,
        ..Text::default()
    });
}

pub fn draw_text_center(frame: &mut Frame, pos: Point, content: impl Into<String>, color: Color, size: f32) {
    frame.fill_text(Text {
        content: content.into(),
        position: pos,
        color,
        size: size.into(),
        font: MONO,
        align_x: alignment::Horizontal::Center.into(),
        align_y: alignment::Vertical::Center,
        ..Text::default()
    });
}

/// Draws an open polyline through `pts`.
pub fn draw_polyline(frame: &mut Frame, pts: &[Point], stroke: Stroke<'static>) {
    if pts.len() < 2 {
        return;
    }
    let path = Path::new(|b| {
        b.move_to(pts[0]);
        for &pt in &pts[1..] {
            b.line_to(pt);
        }
    });
    frame.stroke(&path, stroke);
}

/// Draws a subtle filled area between `pts` and horizontal baseline `baseline_y`.
pub fn draw_area_to_baseline(frame: &mut Frame, pts: &[Point], baseline_y: f32, fill: Color) {
    if pts.len() < 2 {
        return;
    }
    let path = Path::new(|b| {
        b.move_to(Point::new(pts[0].x, baseline_y));
        for &pt in pts {
            b.line_to(pt);
        }
        b.line_to(Point::new(pts[pts.len() - 1].x, baseline_y));
        b.close();
    });
    frame.fill(&path, fill);
}

pub fn draw_spring(
    frame: &mut Frame,
    a: Point,
    b: Point,
    coils: usize,
    amplitude: f32,
    color: Color,
    width: f32,
) {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let nx = -dy / len;
    let ny = dx / len;
    let steps = coils * 2;
    let path = Path::new(|pb| {
        pb.move_to(a);
        for i in 1..steps {
            let t = i as f32 / steps as f32;
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            pb.line_to(Point::new(
                a.x + t * dx + sign * amplitude * nx,
                a.y + t * dy + sign * amplitude * ny,
            ));
        }
        pb.line_to(b);
    });
    frame.stroke(&path, solid_stroke(color, width));
}

pub fn draw_dashpot(frame: &mut Frame, a: Point, b: Point, color: Color, width: f32) {
    let mx = 0.5 * (a.x + b.x);
    let my = 0.5 * (a.y + b.y);
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let horizontal = dx.abs() >= dy.abs();
    if horizontal {
        frame.stroke(
            &Path::line(a, Point::new(mx - 6.0, my)),
            solid_stroke(color, width),
        );
        frame.stroke(
            &Path::rectangle(Point::new(mx - 6.0, my - 5.0), Size::new(12.0, 10.0)),
            solid_stroke(color, width),
        );
        frame.stroke(
            &Path::line(Point::new(mx + 6.0, my), b),
            solid_stroke(color, width),
        );
    } else {
        frame.stroke(
            &Path::line(a, Point::new(mx, my - 6.0)),
            solid_stroke(color, width),
        );
        frame.stroke(
            &Path::rectangle(Point::new(mx - 5.0, my - 6.0), Size::new(10.0, 12.0)),
            solid_stroke(color, width),
        );
        frame.stroke(
            &Path::line(Point::new(mx, my + 6.0), b),
            solid_stroke(color, width),
        );
    }
}

pub fn draw_arrow(frame: &mut Frame, a: Point, b: Point, color: Color, width: f32) {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 3.0 {
        return;
    }
    let ux = dx / len;
    let uy = dy / len;
    let head = 6.5_f32.min(len * 0.45);
    frame.stroke(&Path::line(a, b), solid_stroke(color, width));
    let tri = Path::new(|pb| {
        pb.move_to(b);
        pb.line_to(Point::new(
            b.x - ux * head - uy * head * 0.55,
            b.y - uy * head + ux * head * 0.55,
        ));
        pb.line_to(Point::new(
            b.x - ux * head + uy * head * 0.55,
            b.y - uy * head - ux * head * 0.55,
        ));
        pb.close();
    });
    frame.fill(&tri, color);
}

pub fn fmt_tick_exp(v: f64) -> String {
    if v.abs() < 1e-18 {
        "0".to_string()
    } else if v.abs() >= 0.01 && v.abs() < 1000.0 {
        format!("{v:.2}")
    } else {
        format!("{v:.1e}")
    }
}

pub fn fmt_meters_short(xm: f64) -> String {
    if xm.abs() < 1e-6 {
        "0".to_string()
    } else if xm < 1000.0 {
        format!("{}", xm.round() as i64)
    } else if xm < 10_000.0 {
        format!("{:.2}k", xm / 1000.0)
    } else {
        format!("{:.1}k", xm / 1000.0)
    }
}
