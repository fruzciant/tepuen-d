use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::{Point, Rectangle, Renderer, Size, Theme};
use puentes_core::{BatchComparison, TmdMode};

use crate::canvas::helpers::{
    PlotArea, dashed_stroke, draw_arrow, draw_canvas_bg, draw_dashpot, draw_plot_frame,
    draw_polyline, draw_spring, draw_text_center, draw_text_left, draw_text_right, fmt_tick_exp,
    solid_stroke,
};
use crate::theme::{UiPalette, with_alpha};

/// Engineering mechanical schematic of SDOF + TMD + Negative Stiffness (NS-TMD).
pub struct NsTmdDiagramCanvas {
    pub palette: UiPalette,
    pub mode: TmdMode,
    pub stable: bool,
    pub alpha: f64,
}

impl<M> canvas::Program<M> for NsTmdDiagramCanvas {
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

        // Ground plate with hatching
        let gy = h - 26.0;
        frame.fill(
            &Path::rectangle(Point::new(0.0, gy), Size::new(w, 26.0)),
            with_alpha(p.ink_muted, 0.14),
        );
        frame.stroke(
            &Path::line(Point::new(0.0, gy), Point::new(w, gy)),
            solid_stroke(p.border_strong, 1.5),
        );
        let mut hx = 6.0;
        while hx < w {
            frame.stroke(
                &Path::line(Point::new(hx, gy), Point::new(hx - 9.0, h - 4.0)),
                solid_stroke(p.border, 1.0),
            );
            hx += 12.0;
        }

        // Ground seismic arrow
        draw_arrow(
            &mut frame,
            Point::new(14.0, gy - 10.0),
            Point::new(56.0, gy - 10.0),
            p.seismic,
            2.0,
        );
        draw_text_left(&mut frame, Point::new(14.0, gy - 25.0), "ẍg(t)", p.seismic, 9.5);

        // Primary structure block ms + ks/cs
        let sx = w * 0.44;
        let sy = gy - 78.0;
        draw_spring(
            &mut frame,
            Point::new(sx - 16.0, gy),
            Point::new(sx - 16.0, sy + 18.0),
            5,
            6.0,
            p.structure,
            1.5,
        );
        draw_dashpot(
            &mut frame,
            Point::new(sx + 16.0, gy),
            Point::new(sx + 16.0, sy + 18.0),
            p.structure,
            1.4,
        );
        draw_text_right(&mut frame, Point::new(sx - 26.0, gy - 32.0), "ks", p.structure, 9.5);
        draw_text_left(&mut frame, Point::new(sx + 26.0, gy - 38.0), "cs", p.structure, 9.5);

        let ms_box = Path::rectangle(Point::new(sx - 44.0, sy - 18.0), Size::new(88.0, 36.0));
        frame.fill(&ms_box, with_alpha(p.structure, if p.is_dark { 0.20 } else { 0.12 }));
        frame.stroke(&ms_box, solid_stroke(p.structure, 1.8));
        draw_text_center(&mut frame, Point::new(sx, sy - 4.0), "ms", p.structure, 11.0);
        draw_text_center(&mut frame, Point::new(sx, sy + 9.0), "Estructura", p.ink_muted, 8.5);

        // TMD / NS-TMD assembly
        if self.mode != TmdMode::None {
            let tdy = sy - 86.0;
            draw_spring(
                &mut frame,
                Point::new(sx - 18.0, sy - 18.0),
                Point::new(sx - 18.0, tdy + 15.0),
                5,
                5.5,
                p.ok,
                1.5,
            );
            draw_dashpot(
                &mut frame,
                Point::new(sx + 18.0, sy - 18.0),
                Point::new(sx + 18.0, tdy + 15.0),
                p.tmd,
                1.5,
            );
            draw_text_right(
                &mut frame,
                Point::new(sx - 28.0, 0.5 * (sy - 18.0 + tdy + 15.0)),
                "kd",
                p.ok,
                9.5,
            );
            draw_text_left(
                &mut frame,
                Point::new(sx + 28.0, 0.5 * (sy - 18.0 + tdy + 15.0) - 5.0),
                "cd",
                p.tmd,
                9.5,
            );

            let md_col = p.mode_color(self.mode);
            let md_box = Path::rectangle(Point::new(sx - 36.0, tdy - 15.0), Size::new(72.0, 30.0));
            frame.fill(&md_box, with_alpha(md_col, if p.is_dark { 0.22 } else { 0.13 }));
            frame.stroke(&md_box, solid_stroke(md_col, 1.8));
            draw_text_center(&mut frame, Point::new(sx, tdy - 3.0), "md", md_col, 10.5);
            draw_text_center(
                &mut frame,
                Point::new(sx, tdy + 8.0),
                if self.mode == TmdMode::NsTmd { "NS-TMD" } else { "TMD" },
                p.ink_muted,
                8.0,
            );

            if self.mode == TmdMode::NsTmd {
                let wall_x = w - 18.0;
                draw_spring(
                    &mut frame,
                    Point::new(sx + 36.0, tdy),
                    Point::new(wall_x, tdy),
                    4,
                    5.0,
                    p.nstmd,
                    1.6,
                );
                frame.stroke(
                    &Path::line(Point::new(wall_x, tdy - 14.0), Point::new(wall_x, tdy + 14.0)),
                    solid_stroke(p.nstmd, 2.2),
                );
                draw_text_center(
                    &mut frame,
                    Point::new(0.5 * (sx + 36.0 + wall_x), tdy - 14.0),
                    format!("kn (α={:.2})", self.alpha),
                    p.nstmd,
                    9.0,
                );
            }
        }

        // Top right stability badge
        let (st_txt, st_col) = match self.mode {
            TmdMode::None => ("SIN CONTROL", p.ink_muted),
            TmdMode::Tmd => ("TMD ESTABLE", p.ok),
            TmdMode::NsTmd if self.stable => ("NS-TMD ESTABLE", p.ok),
            TmdMode::NsTmd => ("NS-TMD INESTABLE", p.nstmd),
        };
        draw_text_right(&mut frame, Point::new(w - 10.0, 14.0), st_txt, st_col, 9.5);
        frame.stroke(
            &Path::rectangle(Point::ORIGIN, bounds.size()),
            solid_stroke(p.border, 1.0),
        );

        vec![frame.into_geometry()]
    }
}

/// Full 12-second deterministic RK4 batch overlay comparing Sin control, TMD, and NS-TMD.
pub struct BatchOverlayCanvas<'a> {
    pub palette: UiPalette,
    pub batch: &'a BatchComparison,
    pub show_accel: bool,
}

impl<'a, M> canvas::Program<M> for BatchOverlayCanvas<'a> {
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
        let area = PlotArea::inset(bounds.size(), 68.0, 16.0, 26.0, 28.0);
        draw_plot_frame(&mut frame, area, p, 12, true);

        let (s_none, s_tmd, s_ns, unit, title) = if self.show_accel {
            (
                &self.batch.none.a_abs,
                &self.batch.tmd.a_abs,
                &self.batch.nstmd.a_abs,
                "m/s²",
                "Aceleración absoluta de la estructura as(t) — Comparativa 12 s",
            )
        } else {
            (
                &self.batch.none.xs,
                &self.batch.tmd.xs,
                &self.batch.nstmd.xs,
                "m",
                "Desplazamiento del tablero xs(t) — Comparativa 12 s",
            )
        };

        let t_arr = &self.batch.none.t;
        let t_max = t_arr.last().copied().unwrap_or(12.0).max(1.0);
        let max_v = s_none
            .iter()
            .chain(s_tmd.iter())
            .chain(s_ns.iter())
            .fold(1e-12_f64, |acc, &v| acc.max(v.abs()))
            * 1.08;

        let to_pts = |ys: &[f64]| -> Vec<Point> {
            t_arr
                .iter()
                .zip(ys.iter())
                .step_by(3)
                .map(|(&t, &v)| {
                    Point::new(
                        area.map_x((t / t_max) as f32),
                        area.map_y_sym((v / max_v) as f32),
                    )
                })
                .collect()
        };

        // Draw uncontrolled dashed first, then TMD, then NS-TMD on top
        draw_polyline(
            &mut frame,
            &to_pts(s_none),
            dashed_stroke(with_alpha(p.ink_muted, 0.8), 1.4),
        );
        draw_polyline(&mut frame, &to_pts(s_tmd), solid_stroke(p.tmd, 1.8));
        if self.batch.nstmd_stable {
            draw_polyline(&mut frame, &to_pts(s_ns), solid_stroke(p.nstmd, 2.0));
        }

        // Y ticks
        for &fv in &[-1.0, 0.0, 1.0] {
            draw_text_right(
                &mut frame,
                Point::new(area.x - 6.0, area.map_y_sym(fv as f32)),
                fmt_tick_exp(fv * max_v),
                if fv == 0.0 { p.ink_dim } else { p.ink_muted },
                9.0,
            );
        }

        // X ticks
        for s in (0..=12).step_by(2) {
            let frac = s as f32 / 12.0;
            draw_text_center(
                &mut frame,
                Point::new(area.map_x(frac), area.bottom() + 12.0),
                format!("{s}s"),
                p.ink_muted,
                9.0,
            );
        }

        draw_text_left(&mut frame, Point::new(area.x, 6.0), title, p.ink, 10.0);
        draw_text_right(
            &mut frame,
            Point::new(area.right(), 11.0),
            format!("-- Sin control   ── TMD   ── NS-TMD [{unit}]"),
            p.ink_muted,
            9.0,
        );

        vec![frame.into_geometry()]
    }
}
