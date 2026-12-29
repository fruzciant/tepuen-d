use std::collections::VecDeque;
use std::f64::consts::PI;

use iced::mouse;
use iced::widget::canvas::{self, Action, Event, Frame, Geometry, Path};
use iced::{Point, Rectangle, Renderer, Size, Theme};
use puentes_core::{BodyWaveParams, EARTH_LAYERS, LayerWaveParams, Sample, TmdMode};

use crate::canvas::helpers::{
    PlotArea, dashed_stroke, draw_area_to_baseline, draw_canvas_bg, draw_plot_frame, draw_polyline,
    draw_text_center, draw_text_left, draw_text_right, fmt_meters_short, fmt_tick_exp, solid_stroke,
};
use crate::theme::{UiPalette, rgb, with_alpha};

const FIXED_X: f64 = 800.0;
const FIXED_T: f64 = 4.0;

/// Traveling harmonic body wave u(x, t) = A * sin(k*x - omega*t).
pub struct BodyWaveCanvas {
    pub palette: UiPalette,
    pub wave: BodyWaveParams,
    pub time: f64,
    pub zoom_x: f64,
}

impl<M> canvas::Program<M> for BodyWaveCanvas {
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
        let area = PlotArea::inset(bounds.size(), 66.0, 16.0, 26.0, 32.0);
        draw_plot_frame(&mut frame, area, p, 8, true);

        let x_max = FIXED_X / self.zoom_x;
        let a_ref = self.wave.a.max(1e-12);
        let steps = 240;
        let pts: Vec<Point> = (0..=steps)
            .map(|i| {
                let frac = i as f64 / steps as f64;
                let xm = frac * x_max;
                let u = self.wave.a * (self.wave.k * xm - self.wave.omega * self.time).sin();
                Point::new(area.map_x(frac as f32), area.map_y_sym((u / a_ref) as f32))
            })
            .collect();

        draw_area_to_baseline(
            &mut frame,
            &pts,
            area.mid_y(),
            with_alpha(p.structure, if p.is_dark { 0.16 } else { 0.10 }),
        );
        draw_polyline(&mut frame, &pts, solid_stroke(p.structure, 2.2));

        // Wavelength bracket
        let lam_px = (self.wave.lambda / x_max) as f32 * area.w;
        let ay = area.y + 11.0;
        let lam_lbl = if self.wave.lambda < 1000.0 {
            format!("λ = {:.0} m", self.wave.lambda)
        } else {
            format!("λ = {:.2} km", self.wave.lambda / 1000.0)
        };
        if lam_px > 24.0 && area.x + lam_px < area.right() - 6.0 {
            frame.stroke(
                &Path::line(Point::new(area.x + 2.0, ay), Point::new(area.x + lam_px, ay)),
                solid_stroke(p.seismic, 1.4),
            );
            for &bx in &[area.x + 2.0, area.x + lam_px] {
                frame.stroke(
                    &Path::line(Point::new(bx, ay - 4.0), Point::new(bx, ay + 4.0)),
                    solid_stroke(p.seismic, 1.4),
                );
            }
            draw_text_center(
                &mut frame,
                Point::new(area.x + lam_px * 0.5, ay - 9.0),
                lam_lbl,
                p.seismic,
                9.5,
            );
        } else {
            draw_text_left(&mut frame, Point::new(area.x + 4.0, 6.0), lam_lbl, p.seismic, 9.5);
        }

        // Y ticks
        for &fv in &[-1.0, 0.0, 1.0] {
            draw_text_right(
                &mut frame,
                Point::new(area.x - 6.0, area.map_y_sym(fv as f32)),
                fmt_tick_exp(fv * a_ref),
                if fv == 0.0 { p.ink_dim } else { p.structure },
                9.0,
            );
        }
        // X ticks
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
        draw_text_center(
            &mut frame,
            Point::new(area.x + area.w * 0.5, bounds.height - 8.0),
            "x [m]",
            p.ink_dim,
            9.5,
        );
        draw_text_right(
            &mut frame,
            Point::new(area.right(), 11.0),
            format!("A = {:.2e} m · v = {:.0} m/s", self.wave.a, self.wave.v),
            p.tmd,
            9.5,
        );

        vec![frame.into_geometry()]
    }
}

/// Live position vs time u(0, t).
pub struct PosTimeCanvas<'a> {
    pub palette: UiPalette,
    pub wave: BodyWaveParams,
    pub history: &'a VecDeque<Sample>,
    pub zoom_t: f64,
}

impl<'a, M> canvas::Program<M> for PosTimeCanvas<'a> {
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
        let area = PlotArea::inset(bounds.size(), 66.0, 16.0, 26.0, 32.0);
        draw_plot_frame(&mut frame, area, p, 8, true);

        let t_win = FIXED_T / self.zoom_t;
        let t_now = self.history.back().map(|s| s.t).unwrap_or(0.0);
        let t_start = t_now - t_win;
        let a_ref = self.wave.a.max(1e-12);

        let mut pts = Vec::new();
        for s in self.history.iter() {
            if s.t >= t_start {
                let fx = ((s.t - t_start) / t_win) as f32;
                let fy = (s.v / a_ref) as f32;
                pts.push(Point::new(area.map_x(fx), area.map_y_sym(fy)));
            }
        }
        if pts.len() > 1 {
            draw_area_to_baseline(
                &mut frame,
                &pts,
                area.mid_y(),
                with_alpha(p.ok, if p.is_dark { 0.16 } else { 0.10 }),
            );
            draw_polyline(&mut frame, &pts, solid_stroke(p.ok, 2.2));
        }
        if let Some(&last) = pts.last() {
            frame.fill(&Path::circle(last, 4.0), p.seismic);
        }

        for &fv in &[-1.0, 0.0, 1.0] {
            draw_text_right(
                &mut frame,
                Point::new(area.x - 6.0, area.map_y_sym(fv as f32)),
                fmt_tick_exp(fv * a_ref),
                if fv == 0.0 { p.ink_dim } else { p.ok },
                9.0,
            );
        }
        for i in 0..=4 {
            let frac = i as f64 / 4.0;
            let tv = t_start + frac * t_win;
            draw_text_center(
                &mut frame,
                Point::new(area.map_x(frac as f32), area.bottom() + 12.0),
                format!("{tv:.2}s"),
                p.ink_muted,
                9.0,
            );
        }
        draw_text_left(
            &mut frame,
            Point::new(area.x, 6.0),
            format!("T = {:.3} s", self.wave.period),
            p.rayleigh,
            9.5,
        );
        draw_text_right(
            &mut frame,
            Point::new(area.right(), 11.0),
            format!("f = {:.2} Hz", self.wave.f0),
            p.tmd,
            9.5,
        );
        draw_text_center(
            &mut frame,
            Point::new(area.x + area.w * 0.5, bounds.height - 8.0),
            "t [s]",
            p.ink_dim,
            9.5,
        );

        vec![frame.into_geometry()]
    }
}

/// Analytical curve v(rho) = sqrt(G / rho) with live marker.
pub struct VRhoCanvas {
    pub palette: UiPalette,
    pub wave: BodyWaveParams,
}

impl<M> canvas::Program<M> for VRhoCanvas {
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
        let area = PlotArea::inset(bounds.size(), 50.0, 14.0, 18.0, 28.0);
        draw_plot_frame(&mut frame, area, p, 4, false);

        let r_min = 1000.0;
        let r_max = 5000.0;
        let v_max = (self.wave.g_pa / r_min).sqrt() * 1.1;

        let pts: Vec<Point> = (0..=120)
            .map(|i| {
                let frac = i as f64 / 120.0;
                let r = r_min + frac * (r_max - r_min);
                let v = (self.wave.g_pa / r).sqrt();
                Point::new(area.map_x(frac as f32), area.map_y_01((v / v_max) as f32))
            })
            .collect();

        draw_area_to_baseline(
            &mut frame,
            &pts,
            area.bottom(),
            with_alpha(p.ok, if p.is_dark { 0.14 } else { 0.09 }),
        );
        draw_polyline(&mut frame, &pts, solid_stroke(p.ok, 2.0));

        let cx = area.map_x(((self.wave.rho - r_min) / (r_max - r_min)) as f32);
        let cy = area.map_y_01((self.wave.v / v_max) as f32);
        frame.stroke(
            &Path::line(Point::new(cx, area.y), Point::new(cx, area.bottom())),
            dashed_stroke(with_alpha(p.seismic, 0.7), 1.1),
        );
        frame.stroke(
            &Path::line(Point::new(area.x, cy), Point::new(area.right(), cy)),
            dashed_stroke(with_alpha(p.seismic, 0.7), 1.1),
        );
        frame.fill(&Path::circle(Point::new(cx, cy), 4.5), p.seismic);

        for (i, r) in [1000, 2000, 3000, 4000, 5000].iter().enumerate() {
            draw_text_center(
                &mut frame,
                Point::new(area.map_x(i as f32 / 4.0), area.bottom() + 11.0),
                format!("{r}"),
                p.ink_muted,
                8.5,
            );
        }
        for i in 0..=2 {
            let frac = i as f64 / 2.0;
            let v = frac * v_max;
            draw_text_right(
                &mut frame,
                Point::new(area.x - 5.0, area.map_y_01(frac as f32)),
                format!("{:.1}k", v / 1000.0),
                p.ink_muted,
                8.5,
            );
        }
        draw_text_left(
            &mut frame,
            Point::new(area.x + 4.0, 4.0),
            format!("v = {:.0} m/s", self.wave.v),
            p.seismic,
            9.5,
        );
        draw_text_right(
            &mut frame,
            Point::new(area.right(), 9.0),
            format!("G = {:.0} GPa", self.wave.g_pa / 1e9),
            p.ok,
            9.0,
        );

        vec![frame.into_geometry()]
    }
}

/// Analytical curve T(f) = 1 / f with live marker.
pub struct FTPeriodCanvas {
    pub palette: UiPalette,
    pub wave: BodyWaveParams,
}

impl<M> canvas::Program<M> for FTPeriodCanvas {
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
        let area = PlotArea::inset(bounds.size(), 44.0, 14.0, 18.0, 28.0);
        draw_plot_frame(&mut frame, area, p, 4, false);

        let f_min = 0.5;
        let f_max = 20.0;
        let t_max = 2.15;

        let pts: Vec<Point> = (0..=120)
            .map(|i| {
                let frac = i as f64 / 120.0;
                let f = f_min + frac * (f_max - f_min);
                let t = 1.0 / f;
                Point::new(area.map_x(frac as f32), area.map_y_01((t / t_max) as f32))
            })
            .collect();

        draw_area_to_baseline(
            &mut frame,
            &pts,
            area.bottom(),
            with_alpha(p.rayleigh, if p.is_dark { 0.14 } else { 0.09 }),
        );
        draw_polyline(&mut frame, &pts, solid_stroke(p.rayleigh, 2.0));

        let cx = area.map_x(((self.wave.f0 - f_min) / (f_max - f_min)) as f32);
        let cy = area.map_y_01((self.wave.period / t_max) as f32);
        frame.stroke(
            &Path::line(Point::new(cx, area.y), Point::new(cx, area.bottom())),
            dashed_stroke(with_alpha(p.tmd, 0.75), 1.1),
        );
        frame.stroke(
            &Path::line(Point::new(area.x, cy), Point::new(area.right(), cy)),
            dashed_stroke(with_alpha(p.tmd, 0.75), 1.1),
        );
        frame.fill(&Path::circle(Point::new(cx, cy), 4.5), p.tmd);

        for (i, f) in [1, 5, 10, 15, 20].iter().enumerate() {
            draw_text_center(
                &mut frame,
                Point::new(area.map_x(i as f32 / 4.0), area.bottom() + 11.0),
                format!("{f}Hz"),
                p.ink_muted,
                8.5,
            );
        }
        for tv in [0.0, 1.0, 2.0] {
            draw_text_right(
                &mut frame,
                Point::new(area.x - 5.0, area.map_y_01((tv / t_max) as f32)),
                format!("{tv:.1}s"),
                p.ink_muted,
                8.5,
            );
        }
        draw_text_left(
            &mut frame,
            Point::new(area.x + 4.0, 4.0),
            format!("T = {:.4} s", self.wave.period),
            p.tmd,
            9.5,
        );
        draw_text_right(&mut frame, Point::new(area.right(), 9.0), "T = 1/f", p.rayleigh, 9.0);

        vec![frame.into_geometry()]
    }
}

/// Harmonic phase portrait (u vs du/dt).
pub struct PhaseCanvas {
    pub palette: UiPalette,
    pub wave: BodyWaveParams,
    pub time: f64,
}

impl<M> canvas::Program<M> for PhaseCanvas {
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
        let w = bounds.width;
        let h = bounds.height;
        let cx = w * 0.5;
        let cy = h * 0.5;
        let rx = w * 0.38;
        let ry = h * 0.38;

        frame.stroke(
            &Path::line(Point::new(cx, 12.0), Point::new(cx, h - 12.0)),
            solid_stroke(p.border, 1.0),
        );
        frame.stroke(
            &Path::line(Point::new(12.0, cy), Point::new(w - 12.0, cy)),
            solid_stroke(p.border, 1.0),
        );

        let pts: Vec<Point> = (0..=160)
            .map(|i| {
                let ang = (i as f64 / 160.0) * 2.0 * PI;
                Point::new(cx + rx * ang.sin() as f32, cy - ry * (-ang.cos()) as f32)
            })
            .collect();
        draw_polyline(&mut frame, &pts, solid_stroke(p.rayleigh, 2.0));

        let phase = -self.wave.omega * self.time;
        let dot = Point::new(
            cx + rx * phase.sin() as f32,
            cy - ry * (-phase.cos()) as f32,
        );
        frame.fill(&Path::circle(dot, 4.8), p.seismic);

        draw_text_right(&mut frame, Point::new(w - 8.0, cy - 8.0), "u →", p.ink_muted, 9.5);
        draw_text_left(&mut frame, Point::new(cx + 6.0, 8.0), "du/dt", p.ink_muted, 9.5);
        frame.stroke(
            &Path::rectangle(Point::ORIGIN, bounds.size()),
            solid_stroke(p.border, 1.0),
        );

        vec![frame.into_geometry()]
    }
}

/// Interactive 2D Earth interior cross-section with expanding P/S wave fronts and clickable layers.
pub struct EarthCrossSectionCanvas<F> {
    pub palette: UiPalette,
    pub wave: BodyWaveParams,
    pub time: f64,
    pub epic_x: f64,
    pub bridge_x: f64,
    pub hypo_depth: f64,
    pub selected_layer: usize,
    pub mode: TmdMode,
    pub on_select_layer: F,
}

impl<M, F> canvas::Program<M> for EarthCrossSectionCanvas<F>
where
    F: Fn(usize) -> M,
{
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<M>> {
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            if let Some(pos) = cursor.position_in(bounds) {
                let fy = pos.y / bounds.height.max(1.0);
                for (i, layer) in EARTH_LAYERS.iter().enumerate() {
                    if fy >= layer.frac_y.0 && fy < layer.frac_y.1 && !layer.is_atmosphere() {
                        return Some(Action::publish((self.on_select_layer)(i)));
                    }
                }
            }
        }
        None
    }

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

        // Draw layers
        for (li, layer) in EARTH_LAYERS.iter().enumerate() {
            let y0 = layer.frac_y.0 * h;
            let y1 = layer.frac_y.1 * h;
            let lh = y1 - y0;

            let base_col = if layer.is_atmosphere() {
                p.sky_top
            } else {
                let (r, g, b) = layer.rgb;
                let c = rgb(r, g, b);
                if p.is_dark {
                    with_alpha(c, 0.78)
                } else {
                    with_alpha(c, 0.24)
                }
            };
            frame.fill(&Path::rectangle(Point::new(0.0, y0), Size::new(w, lh)), base_col);

            if li == self.selected_layer {
                frame.fill(
                    &Path::rectangle(Point::new(0.0, y0), Size::new(w, lh)),
                    with_alpha(p.structure, if p.is_dark { 0.20 } else { 0.14 }),
                );
                frame.stroke(
                    &Path::rectangle(Point::new(1.0, y0 + 1.0), Size::new(w - 2.0, lh - 2.0)),
                    solid_stroke(p.structure, 1.8),
                );
            } else if li > 0 {
                frame.stroke(
                    &Path::line(Point::new(0.0, y0), Point::new(w, y0)),
                    if li == 1 || li == 3 || li == 6 {
                        solid_stroke(p.border_strong, 1.4)
                    } else {
                        dashed_stroke(p.border, 0.9)
                    },
                );
            }

            if !layer.is_atmosphere() && lh > 16.0 {
                let txt_col = if p.is_dark { p.ink } else { p.ink };
                draw_text_left(
                    &mut frame,
                    Point::new(8.0, y0 + 4.0),
                    layer.name,
                    txt_col,
                    9.5,
                );
                draw_text_right(
                    &mut frame,
                    Point::new(w - 8.0, y0 + lh * 0.5),
                    format!("{}–{} km", layer.depth_km.0, layer.depth_km.1),
                    p.ink_muted,
                    8.5,
                );
            }
        }

        // Shadow zone label in Outer Core
        let core_y0 = EARTH_LAYERS[6].frac_y.0 * h;
        let core_y1 = EARTH_LAYERS[6].frac_y.1 * h;
        draw_text_center(
            &mut frame,
            Point::new(w * 0.5, 0.5 * (core_y0 + core_y1)),
            "ZONA DE SOMBRA — Ondas S bloqueadas (núcleo externo líquido)",
            p.nstmd,
            9.0,
        );

        // Hypocenter & epicenter
        let surf_y = EARTH_LAYERS[1].frac_y.0 * h;
        let epi_x = (self.epic_x as f32 / 100.0) * w;
        let sub_start = EARTH_LAYERS[1].frac_y.0;
        let sub_end = EARTH_LAYERS[7].frac_y.1;
        let hypo_frac = sub_start + (self.hypo_depth as f32 / 100.0) * (sub_end - sub_start) * 0.90;
        let hypo = Point::new(epi_x, hypo_frac * h);

        // Expanding seismic wavefront rings (P solid, S dashed until outer core)
        let max_r = (w * w + h * h).sqrt();
        let elapsed = (self.time * self.wave.v * 0.000038) as f32;
        for ring in 0..6 {
            let r = (elapsed * 90.0 + ring as f32 * 76.0) % (max_r * 0.80);
            let alpha = (0.65 - r / (max_r * 0.55)).max(0.0);
            if alpha < 0.03 {
                continue;
            }
            frame.stroke(
                &Path::circle(hypo, r),
                solid_stroke(with_alpha(p.seismic, alpha), 1.4),
            );
            if hypo.y + r * 0.85 < core_y0 && r > 12.0 {
                frame.stroke(
                    &Path::circle(hypo, r * 0.85),
                    dashed_stroke(with_alpha(p.rayleigh, alpha * 0.85), 1.1),
                );
            }
        }

        // Clip sky region clean over rings
        frame.fill(&Path::rectangle(Point::ORIGIN, Size::new(w, surf_y)), p.sky_top);

        // Surface line
        frame.stroke(
            &Path::line(Point::new(0.0, surf_y), Point::new(w, surf_y)),
            solid_stroke(p.ok, 1.8),
        );

        // Vertical fault line hypocenter -> epicenter
        frame.stroke(
            &Path::line(hypo, Point::new(epi_x, surf_y)),
            dashed_stroke(with_alpha(p.nstmd, 0.7), 1.2),
        );
        frame.fill(&Path::circle(hypo, 6.0), p.nstmd);
        draw_text_left(
            &mut frame,
            Point::new(hypo.x + 10.0, hypo.y - 6.0),
            "HIPOCENTRO",
            p.nstmd,
            9.0,
        );

        // Epicenter marker
        frame.fill(&Path::circle(Point::new(epi_x, surf_y), 5.5), p.tmd);
        draw_text_left(
            &mut frame,
            Point::new(epi_x + 9.0, surf_y - 16.0),
            "EPICENTRO",
            p.tmd,
            9.0,
        );

        // Compact cable-stayed bridge silhouette on the surface at bridge_x
        let b_cx = (self.bridge_x as f32 / 100.0) * w;
        let b_half = (w * 0.14).min(90.0);
        let deck_y = surf_y - 12.0;
        let t_h = (surf_y * 0.55).min(68.0);
        let t1 = b_cx - b_half * 0.42;
        let t2 = b_cx + b_half * 0.42;

        // Cables
        for &tx in &[t1, t2] {
            let top = Point::new(tx, deck_y - t_h);
            for side in [-1.0_f32, 1.0] {
                for c in 1..=4 {
                    let ax = tx + side * (c as f32 / 4.0) * b_half * 0.52;
                    frame.stroke(
                        &Path::line(top, Point::new(ax, deck_y)),
                        solid_stroke(with_alpha(p.structure, 0.65), 0.9),
                    );
                }
            }
            frame.stroke(
                &Path::line(Point::new(tx, surf_y), top),
                solid_stroke(p.structure, 3.0),
            );
        }
        frame.stroke(
            &Path::line(
                Point::new(b_cx - b_half, deck_y),
                Point::new(b_cx + b_half, deck_y),
            ),
            solid_stroke(p.ok, 2.5),
        );
        draw_text_center(
            &mut frame,
            Point::new(b_cx, deck_y - t_h - 11.0),
            format!("PUENTE ({})", self.mode.label()),
            p.structure,
            9.0,
        );

        // Legend in top-left sky
        draw_text_left(
            &mut frame,
            Point::new(10.0, 8.0),
            "Clic en una capa para inspeccionar sus ondas P y S",
            p.ink_muted,
            9.5,
        );
        draw_text_right(
            &mut frame,
            Point::new(w - 10.0, 12.0),
            "── Onda P   - - Onda S",
            p.seismic,
            9.5,
        );

        frame.stroke(
            &Path::rectangle(Point::ORIGIN, bounds.size()),
            solid_stroke(p.border, 1.0),
        );

        vec![frame.into_geometry()]
    }
}

/// P or S wave propagation inside a selected Earth layer.
pub struct LayerWaveCanvas {
    pub palette: UiPalette,
    pub layer_wave: Option<LayerWaveParams>,
    pub is_p_wave: bool,
    pub time: f64,
    pub zoom_x: f64,
}

impl<M> canvas::Program<M> for LayerWaveCanvas {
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
        let area = PlotArea::inset(bounds.size(), 52.0, 12.0, 20.0, 24.0);
        draw_plot_frame(&mut frame, area, p, 6, true);

        let col = if self.is_p_wave { p.seismic } else { p.rayleigh };
        let Some(lp) = self.layer_wave else {
            draw_text_center(
                &mut frame,
                Point::new(area.x + area.w * 0.5, area.mid_y()),
                "Selecciona una capa terrestre",
                p.ink_dim,
                10.0,
            );
            return vec![frame.into_geometry()];
        };

        let vel = if self.is_p_wave {
            Some(lp.v_p)
        } else {
            lp.v_s
        };

        let Some(v) = vel else {
            frame.fill(
                &Path::rectangle(Point::new(area.x, area.y), Size::new(area.w, area.h)),
                with_alpha(p.nstmd, 0.12),
            );
            draw_text_center(
                &mut frame,
                Point::new(area.x + area.w * 0.5, area.mid_y()),
                "ONDA S BLOQUEADA — Medio líquido (núcleo externo)",
                p.nstmd,
                10.0,
            );
            return vec![frame.into_geometry()];
        };

        let x_max = FIXED_X / self.zoom_x;
        let k = 2.0 * PI * lp.f / v;
        let lam = v / lp.f;
        let steps = 180;
        let pts: Vec<Point> = (0..=steps)
            .map(|i| {
                let frac = i as f64 / steps as f64;
                let xm = frac * x_max;
                let u = (k * xm - lp.omega * self.time).sin();
                Point::new(area.map_x(frac as f32), area.map_y_sym(u as f32))
            })
            .collect();

        draw_area_to_baseline(
            &mut frame,
            &pts,
            area.mid_y(),
            with_alpha(col, if p.is_dark { 0.15 } else { 0.10 }),
        );
        draw_polyline(&mut frame, &pts, solid_stroke(col, 2.0));

        draw_text_left(
            &mut frame,
            Point::new(area.x + 2.0, 4.0),
            format!(
                "{} · v = {:.2} km/s · λ = {:.2} km",
                if self.is_p_wave { "Onda P" } else { "Onda S" },
                v / 1000.0,
                lam / 1000.0
            ),
            col,
            9.5,
        );
        for i in 0..=3 {
            let frac = i as f64 / 3.0;
            draw_text_center(
                &mut frame,
                Point::new(area.map_x(frac as f32), area.bottom() + 11.0),
                fmt_meters_short(frac * x_max),
                p.ink_muted,
                8.5,
            );
        }

        vec![frame.into_geometry()]
    }
}
