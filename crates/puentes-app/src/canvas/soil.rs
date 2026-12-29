use std::f64::consts::PI;

use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::{Point, Rectangle, Renderer, Size, Theme};
use puentes_core::SoilWaveParams;

use crate::canvas::helpers::{
    PlotArea, dashed_stroke, draw_area_to_baseline, draw_arrow, draw_canvas_bg, draw_plot_frame,
    draw_polyline, draw_text_center, draw_text_left, draw_text_right, fmt_meters_short,
    fmt_tick_exp, solid_stroke,
};
use crate::theme::{UiPalette, with_alpha};

const FIXED_X: f64 = 800.0;

/// Love surface wave (transverse horizontal displacement).
pub struct LoveWaveCanvas {
    pub palette: UiPalette,
    pub sw: SoilWaveParams,
    pub time: f64,
    pub zoom_x: f64,
}

impl<M> canvas::Program<M> for LoveWaveCanvas {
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
        draw_canvas_bg(&mut frame, p);
        let area = PlotArea::inset(bounds.size(), 68.0, 16.0, 26.0, 30.0);
        draw_plot_frame(&mut frame, area, p, 8, true);

        let col = p.soil_color(self.sw.kind);
        let x_max = FIXED_X / self.zoom_x;
        let a = self.sw.amp_love.max(1e-12);
        let steps = 220;
        let pts: Vec<Point> = (0..=steps)
            .map(|i| {
                let frac = i as f64 / steps as f64;
                let xm = frac * x_max;
                let u = (self.sw.k_love * xm - self.sw.omega * self.time).sin();
                Point::new(area.map_x(frac as f32), area.map_y_sym(u as f32))
            })
            .collect();

        draw_area_to_baseline(
            &mut frame,
            &pts,
            area.mid_y(),
            with_alpha(col, if p.is_dark { 0.16 } else { 0.10 }),
        );
        draw_polyline(&mut frame, &pts, solid_stroke(col, 2.2));

        for &fv in &[-1.0, 0.0, 1.0] {
            draw_text_right(
                &mut frame,
                Point::new(area.x - 6.0, area.map_y_sym(fv as f32)),
                fmt_tick_exp(fv * a),
                if fv == 0.0 { p.ink_dim } else { col },
                9.0,
            );
        }
        for i in 0..=4 {
            let frac = i as f64 / 4.0;
            draw_text_center(
                &mut frame,
                Point::new(area.map_x(frac as f32), area.bottom() + 12.0),
                fmt_meters_short(frac * x_max),
                p.ink_muted,
                9.0,
            );
        }

        draw_text_left(
            &mut frame,
            Point::new(area.x, 6.0),
            format!("Onda Love · λL = {:.1} m", self.sw.lambda_love),
            col,
            9.5,
        );
        draw_text_right(
            &mut frame,
            Point::new(area.right(), 11.0),
            format!("vL = {:.0} m/s · A = {:.2e} m", self.sw.v_love, a),
            p.ink_muted,
            9.5,
        );

        vec![frame.into_geometry()]
    }
}

/// Rayleigh surface wave with retrograde elliptical particle orbits.
pub struct RayleighWaveCanvas {
    pub palette: UiPalette,
    pub sw: SoilWaveParams,
    pub time: f64,
    pub zoom_x: f64,
}

impl<M> canvas::Program<M> for RayleighWaveCanvas {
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
        draw_canvas_bg(&mut frame, p);
        let area = PlotArea::inset(bounds.size(), 68.0, 16.0, 26.0, 30.0);
        draw_plot_frame(&mut frame, area, p, 8, true);

        let col = p.rayleigh;
        let x_max = FIXED_X / self.zoom_x;
        let av = (self.sw.amp_rayleigh * 0.71).max(1e-12);
        let steps = 220;
        let pts: Vec<Point> = (0..=steps)
            .map(|i| {
                let frac = i as f64 / steps as f64;
                let xm = frac * x_max;
                let u = -(self.sw.k_rayleigh * xm - self.sw.omega * self.time).sin();
                Point::new(area.map_x(frac as f32), area.map_y_sym(u as f32))
            })
            .collect();

        draw_area_to_baseline(
            &mut frame,
            &pts,
            area.mid_y(),
            with_alpha(col, if p.is_dark { 0.16 } else { 0.10 }),
        );
        draw_polyline(&mut frame, &pts, solid_stroke(col, 2.2));

        // 5 retrograde elliptical orbits
        let n_ellipses = 5;
        let rx = (area.w / (n_ellipses as f32 * 5.0)).clamp(10.0, 22.0);
        let rz = (area.h * 0.24).clamp(12.0, 28.0);
        for e in 0..n_ellipses {
            let frac = (e as f64 + 0.5) / n_ellipses as f64;
            let xm = frac * x_max;
            let cx = area.map_x(frac as f32);
            let cy = area.mid_y();
            let phase = self.sw.k_rayleigh * xm - self.sw.omega * self.time;

            let orbit: Vec<Point> = (0..=48)
                .map(|a| {
                    let ang = (a as f64 / 48.0) * 2.0 * PI;
                    Point::new(cx + rx * ang.cos() as f32, cy - rz * (-ang.sin()) as f32)
                })
                .collect();
            draw_polyline(&mut frame, &orbit, dashed_stroke(with_alpha(col, 0.5), 1.0));

            let dot = Point::new(
                cx + rx * phase.cos() as f32,
                cy - rz * (-phase.sin()) as f32,
            );
            frame.fill(&Path::circle(dot, 3.6), col);
        }

        for &fv in &[-1.0, 0.0, 1.0] {
            draw_text_right(
                &mut frame,
                Point::new(area.x - 6.0, area.map_y_sym(fv as f32)),
                fmt_tick_exp(fv * av),
                if fv == 0.0 { p.ink_dim } else { col },
                9.0,
            );
        }
        for i in 0..=4 {
            let frac = i as f64 / 4.0;
            draw_text_center(
                &mut frame,
                Point::new(area.map_x(frac as f32), area.bottom() + 12.0),
                fmt_meters_short(frac * x_max),
                p.ink_muted,
                9.0,
            );
        }

        draw_text_left(
            &mut frame,
            Point::new(area.x, 6.0),
            format!("Onda Rayleigh · λR = {:.1} m (elíptica retrógrada)", self.sw.lambda_rayleigh),
            col,
            9.5,
        );
        draw_text_right(
            &mut frame,
            Point::new(area.right(), 11.0),
            format!("vR = {:.0} m/s · A = {:.2e} m", self.sw.v_rayleigh, self.sw.amp_rayleigh),
            p.ink_muted,
            9.5,
        );

        vec![frame.into_geometry()]
    }
}

/// 2D Soil profile with surface Love arrows, subsurface Rayleigh ellipses, and cable-stayed bridge.
pub struct SoilProfileCanvas {
    pub palette: UiPalette,
    pub sw: SoilWaveParams,
    pub time: f64,
}

impl<M> canvas::Program<M> for SoilProfileCanvas {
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
        let surf_y = h * 0.48;
        let soil_col = p.soil_color(self.sw.kind);

        // Sky
        frame.fill(&Path::rectangle(Point::ORIGIN, Size::new(w, surf_y)), p.sky_top);

        // Soil strata
        let strata = [
            ("Capa superficial", surf_y, h * 0.08, with_alpha(p.ok, if p.is_dark { 0.22 } else { 0.14 }), p.ok),
            (
                self.sw.kind.meta().name,
                surf_y + h * 0.08,
                h * 0.24,
                with_alpha(soil_col, if p.is_dark { 0.24 } else { 0.16 }),
                soil_col,
            ),
            (
                "Roca base (referencia)",
                surf_y + h * 0.32,
                h * 0.20,
                with_alpha(p.soil_rock, if p.is_dark { 0.22 } else { 0.14 }),
                p.soil_rock,
            ),
        ];

        for (name, y0, sh, fill, border) in strata {
            frame.fill(&Path::rectangle(Point::new(0.0, y0), Size::new(w, sh)), fill);
            frame.stroke(
                &Path::line(Point::new(0.0, y0), Point::new(w, y0)),
                solid_stroke(with_alpha(border, 0.7), 1.3),
            );
            draw_text_left(&mut frame, Point::new(8.0, y0 + 5.0), name, border, 9.0);
        }

        // Visual deformation driven by soil amp_factor
        let vis_h = (8.0 * self.sw.amp_factor as f32).min(42.0);
        let vis_v = vis_h * 0.24;

        let disp_h = |xf: f32| -> f32 {
            let phase = self.sw.omega * self.time - (xf as f64) * 2.5;
            vis_h * phase.sin() as f32
        };
        let disp_v = |xf: f32| -> f32 {
            let phase = self.sw.omega * self.time - (xf as f64) * 2.5;
            vis_v * phase.cos() as f32
        };

        // Love arrows along surface
        let n_arrows = 9;
        for i in 0..n_arrows {
            let xf = (i as f32 + 0.5) / n_arrows as f32;
            let xc = xf * w;
            let d = disp_h(xf) * 0.55;
            draw_arrow(
                &mut frame,
                Point::new(xc, surf_y - 3.0),
                Point::new(xc + d, surf_y - 3.0),
                soil_col,
                1.6,
            );
        }

        // Rayleigh ellipses inside active soil stratum
        let ray_y = surf_y + h * 0.20;
        for i in 0..n_arrows {
            let xf = (i as f32 + 0.5) / n_arrows as f32;
            let xc = xf * w;
            let rx = (vis_h * 0.34).min(14.0);
            let rz = rx * 0.65;
            let orbit: Vec<Point> = (0..=28)
                .map(|a| {
                    let ang = (a as f64 / 28.0) * 2.0 * PI;
                    Point::new(xc + rx * ang.cos() as f32, ray_y + rz * ang.sin() as f32)
                })
                .collect();
            draw_polyline(&mut frame, &orbit, dashed_stroke(with_alpha(p.rayleigh, 0.45), 0.9));
            let phase = self.sw.omega * self.time - (xf as f64) * 2.5;
            frame.fill(
                &Path::circle(
                    Point::new(xc + rx * phase.cos() as f32, ray_y - rz * phase.sin() as f32),
                    2.6,
                ),
                p.rayleigh,
            );
        }

        // Cable-stayed bridge responding to surface waves
        let b_cx = w * 0.52;
        let b_span = w * 0.36;
        let b_left = b_cx - b_span;
        let deck_y = surf_y - 16.0;
        let tower_h = (surf_y * 0.64).max(48.0);
        let deck_h = |t: f32| disp_h(t) * (t * std::f32::consts::PI).sin();
        let deck_v = |t: f32| disp_v(t) * (t * std::f32::consts::PI).sin();

        let towers = [b_cx - b_span * 0.28, b_cx + b_span * 0.28];
        for &tx in &towers {
            let xf = ((tx - b_left) / (b_span * 2.0)).clamp(0.0, 1.0);
            let top = Point::new(tx + deck_h(xf) * 0.55, deck_y - tower_h);
            for side in [-1.0_f32, 1.0] {
                for c in 1..=5 {
                    let cx = tx + side * c as f32 * (b_span * 0.28 / 5.0);
                    let xfc = ((cx - b_left) / (b_span * 2.0)).clamp(0.0, 1.0);
                    frame.stroke(
                        &Path::line(top, Point::new(cx + deck_h(xfc), deck_y + deck_v(xfc))),
                        solid_stroke(with_alpha(p.structure, 0.55), 0.9),
                    );
                }
            }
            frame.stroke(
                &Path::line(Point::new(tx, surf_y), top),
                solid_stroke(p.structure, 3.2),
            );
        }

        let deck_pts: Vec<Point> = (0..=64)
            .map(|s| {
                let xf = s as f32 / 64.0;
                Point::new(b_left + xf * b_span * 2.0 + deck_h(xf), deck_y + deck_v(xf))
            })
            .collect();
        draw_polyline(&mut frame, &deck_pts, solid_stroke(p.ok, 2.6));

        // Top right badge
        draw_text_right(
            &mut frame,
            Point::new(w - 10.0, 14.0),
            format!("AMPLIFICACIÓN ×{:.2} vs ROCA", self.sw.amp_factor),
            soil_col,
            10.5,
        );
        draw_text_left(
            &mut frame,
            Point::new(10.0, 8.0),
            "→ Love (superficie)   ● Rayleigh (subsuelo)",
            p.ink_muted,
            9.5,
        );

        frame.stroke(
            &Path::rectangle(Point::ORIGIN, bounds.size()),
            solid_stroke(p.border, 1.0),
        );

        vec![frame.into_geometry()]
    }
}

/// 3-soil bar chart comparing Love or Rayleigh amplitudes.
pub struct AmplitudeCompareCanvas {
    pub palette: UiPalette,
    pub soils: [SoilWaveParams; 3],
    pub is_love: bool,
}

impl<M> canvas::Program<M> for AmplitudeCompareCanvas {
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
        draw_canvas_bg(&mut frame, p);
        let area = PlotArea::inset(bounds.size(), 58.0, 14.0, 22.0, 34.0);
        draw_plot_frame(&mut frame, area, p, 3, false);

        let vals: [f64; 3] = self.soils.map(|s| {
            if self.is_love {
                s.amp_love
            } else {
                s.amp_rayleigh
            }
        });
        let max_v = vals.iter().copied().fold(1e-12_f64, f64::max) * 1.18;

        for (i, sw) in self.soils.iter().enumerate() {
            let slot_w = area.w / 3.0;
            let bar_w = slot_w * 0.48;
            let bx = area.x + i as f32 * slot_w + (slot_w - bar_w) * 0.5;
            let frac = (vals[i] / max_v) as f32;
            let by = area.map_y_01(frac);
            let bh = area.bottom() - by;
            let col = p.soil_color(sw.kind);

            frame.fill(
                &Path::rectangle(Point::new(bx, by), Size::new(bar_w, bh)),
                with_alpha(col, if p.is_dark { 0.72 } else { 0.80 }),
            );
            draw_text_center(
                &mut frame,
                Point::new(bx + bar_w * 0.5, by - 9.0),
                format!("{:.2e}", vals[i]),
                col,
                9.0,
            );
            draw_text_center(
                &mut frame,
                Point::new(bx + bar_w * 0.5, area.bottom() + 11.0),
                sw.kind.meta().short_label,
                col,
                9.5,
            );
            let vel = if self.is_love { sw.v_love } else { sw.v_rayleigh };
            draw_text_center(
                &mut frame,
                Point::new(bx + bar_w * 0.5, area.bottom() + 23.0),
                format!("v={vel:.0} m/s"),
                p.ink_dim,
                8.5,
            );
        }

        for i in 0..=2 {
            let frac = i as f64 / 2.0;
            draw_text_right(
                &mut frame,
                Point::new(area.x - 6.0, area.map_y_01(frac as f32)),
                fmt_tick_exp(frac * max_v),
                p.ink_muted,
                8.5,
            );
        }
        draw_text_left(
            &mut frame,
            Point::new(area.x, 5.0),
            if self.is_love {
                "Amplitud Onda Love [m]"
            } else {
                "Amplitud Onda Rayleigh [m]"
            },
            if self.is_love { p.ink } else { p.rayleigh },
            9.5,
        );

        vec![frame.into_geometry()]
    }
}
