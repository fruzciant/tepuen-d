use std::f32::consts::PI;

use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme};
use puentes_core::{SoilKind, TmdMode};

use crate::canvas::helpers::{
    dashed_stroke, draw_arrow, draw_dashpot, draw_spring, draw_text_center, draw_text_left,
    draw_text_right, solid_stroke,
};
use crate::theme::{UiPalette, with_alpha};
use crate::widgets::fmt_disp;

pub struct BridgeCanvas {
    pub palette: UiPalette,
    pub live_xs: f64,
    pub live_xd: f64,
    pub xs_scale: f64,
    pub mode: TmdMode,
    pub soil: SoilKind,
    pub amp_factor: f64,
    pub time: f64,
    pub stable: bool,
}

impl<M> canvas::Program<M> for BridgeCanvas {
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
        let w = bounds.width;
        let h = bounds.height;
        let p = self.palette;

        // Clean technical daylight/night sky backdrop (no cluttered stars/glow slop)
        let sky = Path::rectangle(Point::ORIGIN, Size::new(w, h));
        frame.fill(&sky, p.canvas_bg);

        // Subtle engineering drafting grid in background
        let grid_step = 32.0;
        let mut gx = grid_step;
        while gx < w {
            frame.stroke(
                &Path::line(Point::new(gx, 0.0), Point::new(gx, h)),
                solid_stroke(with_alpha(p.grid, 0.75), 0.7),
            );
            gx += grid_step;
        }
        let mut gy = grid_step;
        while gy < h {
            frame.stroke(
                &Path::line(Point::new(0.0, gy), Point::new(w, gy)),
                solid_stroke(with_alpha(p.grid, 0.75), 0.7),
            );
            gy += grid_step;
        }

        // Ground strip colored by active soil
        let ground_y = h - 34.0;
        let soil_col = p.soil_color(self.soil);
        frame.fill(
            &Path::rectangle(Point::new(0.0, ground_y), Size::new(w, h - ground_y)),
            with_alpha(soil_col, if p.is_dark { 0.16 } else { 0.12 }),
        );
        // Diagonal geological hatch marks
        let mut hx = -20.0;
        while hx < w + 20.0 {
            frame.stroke(
                &Path::line(
                    Point::new(hx, ground_y + 2.0),
                    Point::new(hx - 14.0, h - 2.0),
                ),
                solid_stroke(with_alpha(soil_col, 0.28), 1.0),
            );
            hx += 16.0;
        }
        frame.stroke(
            &Path::line(Point::new(0.0, ground_y), Point::new(w, ground_y)),
            solid_stroke(with_alpha(soil_col, 0.8), 1.8),
        );

        // Bridge geometry
        let b_cx = w * 0.5;
        let span = w * 0.40;
        let b_left = b_cx - span;
        let b_right = b_cx + span;
        let deck_y = ground_y - 34.0;
        let tower_h = (h * 0.54).min(deck_y - 54.0).max(70.0);
        let tower_w = 13.0;

        let scale = self.xs_scale.max(1e-14);
        let px_per_m = (span as f64 * 0.36) / scale;
        let dx_base = (self.live_xs * px_per_m).clamp(-(span as f64) * 0.42, span as f64 * 0.42) as f32;
        let dx_tmd = (self.live_xd * px_per_m).clamp(-(span as f64) * 0.46, span as f64 * 0.46) as f32;
        let dv_amp = dx_base.abs() * 0.16;

        let deck_disp = |t: f32| dx_base * (t * PI).sin();
        let deck_vdisp = |t: f32| dv_amp * (t * PI).sin() * (self.time as f32 * 1.7).cos();

        // Strain-mapped tower color (from cobalt structure -> amber -> crimson)
        let strain = (dx_base.abs() / (tower_h * 0.22).max(1.0)).clamp(0.0, 1.0);
        let tower_col = lerp_color(p.structure, p.nstmd, strain);

        // Foundation piers
        for &fx in &[
            b_left,
            b_right,
            b_cx - span * 0.45,
            b_cx + span * 0.45,
        ] {
            let t = ((fx - b_left) / (span * 2.0)).clamp(0.0, 1.0);
            let dx = deck_disp(t) * 0.12;
            let pier = Path::rectangle(Point::new(fx - 5.0 + dx, ground_y), Size::new(10.0, 22.0));
            frame.fill(&pier, with_alpha(p.ink_muted, 0.25));
            frame.stroke(&pier, solid_stroke(p.border_strong, 1.2));
        }

        // Stay cables (drawn behind pylons and deck)
        let towers = [b_cx - span * 0.28, b_cx + span * 0.28];
        let n_cables = 8;
        for (ti, &tx) in towers.iter().enumerate() {
            let t0 = ((tx - b_left) / (span * 2.0)).clamp(0.0, 1.0);
            let t_dx = deck_disp(t0) * 0.65;
            let top = Point::new(tx + t_dx, deck_y - tower_h + 7.0);
            for side in [-1.0_f32, 1.0] {
                for c in 1..=n_cables {
                    let outer_side = (ti == 0 && side < 0.0) || (ti == 1 && side > 0.0);
                    let factor = if outer_side { 1.0 } else { 0.65 };
                    let cx = tx + side * (c as f32) * (span * 0.26 / n_cables as f32) * factor;
                    let ct = ((cx - b_left) / (span * 2.0)).clamp(0.0, 1.0);
                    let cdx = deck_disp(ct);
                    let cdv = deck_vdisp(ct);
                    let alpha = (0.62 - c as f32 * 0.045).max(0.18);
                    frame.stroke(
                        &Path::line(top, Point::new(cx + cdx, deck_y + cdv)),
                        solid_stroke(with_alpha(p.structure, alpha), 1.0),
                    );
                }
            }
        }

        // Pylons + TMD/NS-TMD mechanism on top of each tower
        for (ti, &tx) in towers.iter().enumerate() {
            let t = ((tx - b_left) / (span * 2.0)).clamp(0.0, 1.0);
            let dx = deck_disp(t) * 0.65;

            let pylon = Path::new(|pb| {
                pb.move_to(Point::new(tx - tower_w * 0.5 + dx * 0.12, deck_y + 4.0));
                pb.line_to(Point::new(tx + tower_w * 0.5 + dx * 0.12, deck_y + 4.0));
                pb.line_to(Point::new(tx + tower_w * 0.36 + dx, deck_y - tower_h));
                pb.line_to(Point::new(tx - tower_w * 0.36 + dx, deck_y - tower_h));
                pb.close();
            });
            frame.fill(&pylon, with_alpha(tower_col, if p.is_dark { 0.22 } else { 0.15 }));
            frame.stroke(&pylon, solid_stroke(tower_col, 2.0));

            // Crossbeam
            frame.stroke(
                &Path::line(
                    Point::new(tx - 13.0 + dx, deck_y - tower_h + 4.0),
                    Point::new(tx + 13.0 + dx, deck_y - tower_h + 4.0),
                ),
                solid_stroke(tower_col, 2.6),
            );
            draw_text_center(
                &mut frame,
                Point::new(tx + dx, deck_y - tower_h - 8.0),
                format!("T{}", ti + 1),
                tower_col,
                9.5,
            );

            // TMD / NS-TMD mass assembly
            if self.mode != TmdMode::None {
                let tmd_w = 28.0;
                let tmd_h = 15.0;
                let tdx = tx + dx + dx_tmd.clamp(-span * 0.35, span * 0.35);
                let tmd_y = deck_y - tower_h - tmd_h - 17.0;
                let t_col = p.mode_color(self.mode);

                // Spring kd
                let sp_y = tmd_y + tmd_h * 0.5;
                draw_spring(
                    &mut frame,
                    Point::new(tx + dx, sp_y),
                    Point::new(tdx, sp_y),
                    5,
                    4.0,
                    p.ok,
                    1.2,
                );
                // Dashpot cd
                draw_dashpot(
                    &mut frame,
                    Point::new(tx + dx, sp_y + 9.0),
                    Point::new(tdx, sp_y + 9.0),
                    p.tmd,
                    1.1,
                );
                // Vertical reference dashed link
                frame.stroke(
                    &Path::line(
                        Point::new(tdx, tmd_y + tmd_h),
                        Point::new(tx + dx, deck_y - tower_h + 4.0),
                    ),
                    dashed_stroke(with_alpha(t_col, 0.5), 1.0),
                );
                // Mass block
                let box_path = Path::rectangle(
                    Point::new(tdx - tmd_w * 0.5, tmd_y),
                    Size::new(tmd_w, tmd_h),
                );
                frame.fill(&box_path, with_alpha(t_col, if p.is_dark { 0.25 } else { 0.16 }));
                frame.stroke(&box_path, solid_stroke(t_col, 1.8));
                draw_text_center(
                    &mut frame,
                    Point::new(tdx, tmd_y + tmd_h * 0.5),
                    if self.mode == TmdMode::NsTmd { "NS" } else { "md" },
                    t_col,
                    8.5,
                );
            }
        }

        // Deformed deck girder
        let n_seg = 72;
        let deck_pts: Vec<Point> = (0..=n_seg)
            .map(|s| {
                let t = s as f32 / n_seg as f32;
                let sx = b_left + t * span * 2.0;
                Point::new(sx + deck_disp(t), deck_y + deck_vdisp(t))
            })
            .collect();

        // Girder thickness ribbon
        let deck_under: Vec<Point> = deck_pts
            .iter()
            .map(|pt| Point::new(pt.x, pt.y + 6.0))
            .collect();
        let girder_stroke = solid_stroke(with_alpha(p.ok, 0.22), 9.0);
        crate::canvas::helpers::draw_polyline(&mut frame, &deck_under, girder_stroke);
        crate::canvas::helpers::draw_polyline(&mut frame, &deck_pts, solid_stroke(p.ok, 2.8));

        // Vertical stiffening ribs
        for r in 0..=16 {
            let t = r as f32 / 16.0;
            let sx = b_left + t * span * 2.0;
            let dx = deck_disp(t);
            let dv = deck_vdisp(t);
            frame.stroke(
                &Path::line(
                    Point::new(sx + dx, deck_y + dv - 3.0),
                    Point::new(sx + dx, deck_y + dv + 9.0),
                ),
                solid_stroke(with_alpha(p.ok, 0.6), 1.3),
            );
        }

        // Mid-span displacement vector & value
        if dx_base.abs() > 1.5 {
            let ay = deck_y - 16.0;
            let end_x = b_cx + dx_base;
            draw_arrow(
                &mut frame,
                Point::new(b_cx, ay),
                Point::new(end_x, ay),
                p.nstmd,
                1.8,
            );
            let txt = format!("xs = {}", fmt_disp(self.live_xs));
            if dx_base >= 0.0 {
                draw_text_left(&mut frame, Point::new(end_x + 7.0, ay - 6.0), txt, p.nstmd, 10.0);
            } else {
                draw_text_right(&mut frame, Point::new(end_x - 7.0, ay), txt, p.nstmd, 10.0);
            }
        }

        // Top engineering telemetry bar
        let mode_col = p.mode_color(self.mode);
        let status_txt = match self.mode {
            TmdMode::None => "SIN CONTROL — Amortiguamiento estructural propio cs",
            TmdMode::Tmd => "TMD — Amortiguador de masa sintonizada tradicional",
            TmdMode::NsTmd => {
                if self.stable {
                    "NS-TMD — Rigidez negativa activa (ESTABLE)"
                } else {
                    "NS-TMD — INESTABLE (ajusta α > α_lím)"
                }
            }
        };
        draw_text_left(&mut frame, Point::new(12.0, 10.0), status_txt, mode_col, 10.5);
        draw_text_right(
            &mut frame,
            Point::new(w - 12.0, 15.0),
            format!(
                "{} · ×{:.2} · Esfuerzo {:>3.0}%",
                self.soil.meta().short_label,
                self.amp_factor,
                strain * 100.0
            ),
            p.ink_muted,
            10.0,
        );

        // Ground caption
        draw_text_left(
            &mut frame,
            Point::new(12.0, ground_y + 10.0),
            format!(
                "{} ({}) · vS = {:.0} m/s · ρ = {:.0} kg/m³",
                self.soil.meta().name,
                self.soil.meta().soil_class,
                self.soil.meta().vs,
                self.soil.meta().rho
            ),
            soil_col,
            10.0,
        );

        // Outer border
        frame.stroke(
            &Path::rectangle(Point::ORIGIN, Size::new(w, h)),
            solid_stroke(p.border, 1.0),
        );

        vec![frame.into_geometry()]
    }
}

fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::from_rgba(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.0,
    )
}
