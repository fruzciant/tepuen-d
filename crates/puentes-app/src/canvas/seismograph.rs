use std::collections::VecDeque;

use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme};
use puentes_core::Sample;

use crate::canvas::helpers::{
    PlotArea, dashed_stroke, draw_area_to_baseline, draw_canvas_bg, draw_plot_frame, draw_polyline,
    draw_text_center, draw_text_left, draw_text_right, fmt_tick_exp, solid_stroke,
};
use crate::theme::{UiPalette, with_alpha};

pub struct ChannelData<'a> {
    pub label: &'static str,
    pub unit: &'static str,
    pub color: Color,
    pub history: &'a VecDeque<Sample>,
    pub max_val: f64,
}

/// 3-channel real-time seismograph (ground acceleration, bridge displacement, damper displacement).
pub struct SeismographCanvas<'a> {
    pub palette: UiPalette,
    pub time: f64,
    pub window_sec: f64,
    pub channels: [ChannelData<'a>; 3],
}

impl<'a, M> canvas::Program<M> for SeismographCanvas<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let p = self.palette;
        let w = bounds.width;
        let h = bounds.height;
        draw_canvas_bg(&mut frame, p);

        let left_margin = 92.0;
        let right_margin = 16.0;
        let bottom_axis = 24.0;
        let n = self.channels.len();
        let row_h = (h - bottom_axis) / n as f32;
        let t_now = self.time;
        let t_start = t_now - self.window_sec;

        for (ci, ch) in self.channels.iter().enumerate() {
            let y0 = ci as f32 * row_h;
            let area = PlotArea {
                x: left_margin,
                y: y0 + 8.0,
                w: (w - left_margin - right_margin).max(30.0),
                h: (row_h - 14.0).max(24.0),
            };

            if ci % 2 == 1 {
                frame.fill(
                    &Path::rectangle(Point::new(0.0, y0), Size::new(w, row_h)),
                    with_alpha(p.surface_alt, 0.55),
                );
            }
            if ci > 0 {
                frame.stroke(
                    &Path::line(Point::new(0.0, y0), Point::new(w, y0)),
                    solid_stroke(p.border, 1.0),
                );
            }

            draw_plot_frame(&mut frame, area, p, 10, true);

            // Channel label + scale on left gutter
            draw_text_right(
                &mut frame,
                Point::new(left_margin - 8.0, area.mid_y() - 7.0),
                ch.label,
                ch.color,
                11.0,
            );
            draw_text_right(
                &mut frame,
                Point::new(left_margin - 8.0, area.mid_y() + 7.0),
                ch.unit,
                p.ink_dim,
                9.0,
            );

            let max_v = ch.max_val.max(1e-12);
            draw_text_right(
                &mut frame,
                Point::new(left_margin - 8.0, area.y + 8.0),
                format!("±{}", fmt_tick_exp(max_v)),
                p.ink_muted,
                8.5,
            );

            let mut pts = Vec::new();
            for s in ch.history.iter() {
                if s.t >= t_start {
                    let fx = ((s.t - t_start) / self.window_sec) as f32;
                    let fy = (s.v / max_v) as f32;
                    pts.push(Point::new(area.map_x(fx), area.map_y_sym(fy)));
                }
            }

            if pts.len() > 1 {
                draw_area_to_baseline(
                    &mut frame,
                    &pts,
                    area.mid_y(),
                    with_alpha(ch.color, if p.is_dark { 0.14 } else { 0.10 }),
                );
                draw_polyline(&mut frame, &pts, solid_stroke(ch.color, 1.8));
            }

            if let Some(&last_pt) = pts.last() {
                let last_val = ch.history.back().map(|s| s.v).unwrap_or(0.0);
                frame.fill(&Path::circle(last_pt, 3.8), ch.color);
                let tag = format!("{last_val:.2e}");
                draw_text_right(
                    &mut frame,
                    Point::new(area.right() - 6.0, area.y + 10.0),
                    tag,
                    ch.color,
                    9.5,
                );
            }
        }

        // Shared time axis at bottom
        let axis_y = h - bottom_axis;
        let iw = (w - left_margin - right_margin).max(30.0);
        for g in 0..=10 {
            let frac = g as f32 / 10.0;
            let px = left_margin + frac * iw;
            frame.stroke(
                &Path::line(Point::new(px, axis_y - 4.0), Point::new(px, axis_y + 2.0)),
                solid_stroke(p.border_strong, 1.0),
            );
            if g % 2 == 0 {
                let t = t_start + frac as f64 * self.window_sec;
                draw_text_center(
                    &mut frame,
                    Point::new(px, axis_y + 11.0),
                    format!("{t:.1}s"),
                    p.ink_muted,
                    9.0,
                );
            }
        }

        // Playhead vertical line
        frame.stroke(
            &Path::line(
                Point::new(w - right_margin, 6.0),
                Point::new(w - right_margin, axis_y),
            ),
            dashed_stroke(with_alpha(p.seismic, 0.55), 1.1),
        );

        frame.stroke(
            &Path::rectangle(Point::ORIGIN, Size::new(w, h)),
            solid_stroke(p.border, 1.0),
        );

        vec![frame.into_geometry()]
    }
}

/// Single-channel live RK4 response trace with optional dashed uncontrolled reference overlay.
pub struct LiveResponseCanvas<'a> {
    pub palette: UiPalette,
    pub label: &'a str,
    pub unit: &'a str,
    pub color: Color,
    pub time: f64,
    pub window_sec: f64,
    pub history: &'a VecDeque<Sample>,
    pub ref_t: Option<&'a [f64]>,
    pub ref_y: Option<&'a [f64]>,
}

impl<'a, M> canvas::Program<M> for LiveResponseCanvas<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let p = self.palette;
        let w = bounds.width;
        let h = bounds.height;
        draw_canvas_bg(&mut frame, p);

        let area = PlotArea::inset(bounds.size(), 68.0, 14.0, 22.0, 24.0);
        draw_plot_frame(&mut frame, area, p, 10, true);

        let mut max_v = 1e-12_f64;
        for s in self.history.iter() {
            max_v = max_v.max(s.v.abs());
        }
        if let Some(ry) = self.ref_y {
            for &v in ry {
                max_v = max_v.max(v.abs());
            }
        }
        max_v *= 1.1;

        let t_now = self.time;
        let t_start = t_now - self.window_sec;

        // Reference dashed trace ("Sin control")
        if let (Some(rt), Some(ry)) = (self.ref_t, self.ref_y) {
            let mut ref_pts = Vec::new();
            for (&t, &v) in rt.iter().zip(ry.iter()).step_by(2) {
                if t >= t_start && t <= t_now + 0.05 {
                    let fx = ((t - t_start) / self.window_sec) as f32;
                    let fy = (v / max_v) as f32;
                    ref_pts.push(Point::new(area.map_x(fx), area.map_y_sym(fy)));
                }
            }
            if ref_pts.len() > 1 {
                draw_polyline(
                    &mut frame,
                    &ref_pts,
                    dashed_stroke(with_alpha(p.ink_muted, 0.7), 1.3),
                );
            }
        }

        // Active live trace
        let mut pts = Vec::new();
        for s in self.history.iter() {
            if s.t >= t_start {
                let fx = ((s.t - t_start) / self.window_sec) as f32;
                let fy = (s.v / max_v) as f32;
                pts.push(Point::new(area.map_x(fx), area.map_y_sym(fy)));
            }
        }
        if pts.len() > 1 {
            draw_area_to_baseline(
                &mut frame,
                &pts,
                area.mid_y(),
                with_alpha(self.color, if p.is_dark { 0.14 } else { 0.09 }),
            );
            draw_polyline(&mut frame, &pts, solid_stroke(self.color, 2.0));
        }
        if let Some(&last_pt) = pts.last() {
            frame.fill(&Path::circle(last_pt, 3.8), self.color);
        }

        // Y-axis ticks
        for &fv in &[-1.0_f64, 0.0, 1.0] {
            let py = area.map_y_sym(fv as f32);
            draw_text_right(
                &mut frame,
                Point::new(area.x - 6.0, py),
                fmt_tick_exp(fv * max_v),
                if fv == 0.0 { p.ink_dim } else { self.color },
                9.0,
            );
        }

        // X-axis ticks
        for g in 0..=5 {
            let frac = g as f32 / 5.0;
            let px = area.map_x(frac);
            let t = t_start + frac as f64 * self.window_sec;
            draw_text_center(
                &mut frame,
                Point::new(px, area.bottom() + 12.0),
                format!("{t:.1}s"),
                p.ink_muted,
                9.0,
            );
        }

        // Header & legend
        draw_text_left(&mut frame, Point::new(area.x, 5.0), self.label, self.color, 10.0);
        if let Some(last) = self.history.back() {
            draw_text_right(
                &mut frame,
                Point::new(area.right(), 11.0),
                format!("{:.2e} {}", last.v, self.unit),
                self.color,
                9.5,
            );
        }

        frame.stroke(
            &Path::rectangle(Point::ORIGIN, Size::new(w, h)),
            solid_stroke(p.border, 1.0),
        );

        vec![frame.into_geometry()]
    }
}
