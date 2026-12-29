//! Section of the Earth. Every layer is a target: clicking it shows its waves below.
use iced::widget::canvas::{self, Action, Cache, Event, Geometry, Path};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, Vector, mouse};
use puentes_core::EARTH_LAYERS;

use super::draw::{self, Label, line};
use crate::Message;
use crate::theme::{MEDIUM, SEMIBOLD, Tokens, mix};

pub struct EarthSection<'a> {
    pub tokens: Tokens,
    pub selected: usize,
    pub cache: &'a Cache,
}

/// Drawn share of the height taken by each layer. The real ones would leave the crust invisible.
const BANDS: [f32; 8] = [0.14, 0.11, 0.11, 0.125, 0.125, 0.13, 0.13, 0.13];
/// Sine of the angle at which the wave paths go down, beside the names.
const RAYS: f32 = -0.3;
/// Distance from the names to the depths. Farther out the layers curve away from their label.
const DEPTHS: f32 = 165.0;
/// Below this width the depths would run into the names. The header still gives the selected one.
const ROOM: f32 = 760.0;
const OUTER_CORE: usize = 6;

struct Dome {
    center: Point,
    /// Outer radius of each layer, plus the bottom edge of the canvas.
    radii: [f32; 9],
}

impl Dome {
    fn new(size: Size) -> Self {
        let sky = BANDS[0] * size.height;
        let surface = size.width;
        let center = Point::new(size.width / 2.0, sky + surface);
        let mut radii = [surface + sky; 9];
        for (i, band) in BANDS.iter().enumerate() {
            radii[i + 1] = radii[i] - band * size.height;
        }
        Self { center, radii }
    }

    fn layer_at(&self, p: Point) -> usize {
        let r = p.distance(self.center);
        (1..8).rev().find(|&i| r <= self.radii[i]).unwrap_or(0)
    }

    /// Point at radius `r` on the ray whose angle from the vertical has sine `side`.
    fn on_ray(&self, r: f32, side: f32) -> Point {
        self.center + Vector::new(r * side, -r * (1.0 - side * side).sqrt())
    }
}

impl EarthSection<'_> {
    /// From steel at the surface to clay at the core, with the tones already used for the soils.
    fn color(&self, layer: usize) -> Color {
        let t = self.tokens;
        match layer {
            0 => t.bg,
            i => mix(t.rock, t.clay, (i - 1) as f32 / 6.0),
        }
    }

    /// Path of a wave from the surface down, with a halo so it reads over any layer.
    fn ray(&self, frame: &mut canvas::Frame, dome: &Dome, side: f32, until: f32, name: &str) {
        let t = self.tokens;
        let (a, b) = (dome.on_ray(dome.radii[1], side), dome.on_ray(until, side));
        draw::segment(frame, a, b, line(t.stage, 5.0));
        draw::segment(frame, a, b, line(t.ink, 2.0));
        Label::new(t.ink).center().font(SEMIBOLD).draw(
            frame,
            dome.on_ray(dome.radii[1] + 13.0, side),
            name,
        );
    }
}

impl canvas::Program<Message> for EarthSection<'_> {
    /// Layer under the cursor.
    type State = Option<usize>;

    fn update(
        &self,
        hovered: &mut Option<usize>,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let Event::Mouse(event) = event else {
            return None;
        };
        let over = cursor
            .position_in(bounds)
            .map(|p| Dome::new(bounds.size()).layer_at(p));
        if let (mouse::Event::ButtonPressed(mouse::Button::Left), Some(layer)) = (event, over) {
            return Some(Action::publish(Message::SelectLayer(layer)).and_capture());
        }
        (*hovered != over).then(|| {
            *hovered = over;
            self.cache.clear();
            Action::request_redraw()
        })
    }

    fn mouse_interaction(
        &self,
        _: &Option<usize>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        hovered: &Option<usize>,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let t = self.tokens;
        let size = bounds.size();
        vec![self.cache.draw(renderer, size, |frame| {
            let dome = Dome::new(size);
            let fill = |i: usize| match i {
                i if i == self.selected => t.ink,
                i if Some(i) == *hovered => mix(self.color(i), t.ink, 0.14),
                i => self.color(i),
            };
            draw::rect(frame, 0.0, 0.0, size.width, size.height, fill(0));
            for i in 1..8 {
                let disc = Path::circle(dome.center, dome.radii[i]);
                frame.fill(&disc, fill(i));
                frame.stroke(&disc, line(t.stage, 1.5));
            }
            self.ray(frame, &dome, RAYS, 0.0, "P");
            let core = dome.radii[OUTER_CORE];
            let s = RAYS + 0.04;
            self.ray(frame, &dome, s, core, "S");
            let (a, b) = (
                dome.on_ray(core, s - 0.018 * size.width / core),
                dome.on_ray(core, s + 0.018 * size.width / core),
            );
            draw::segment(frame, a, b, line(t.stage, 6.0));
            draw::segment(frame, a, b, line(t.ink, 3.0));

            for (i, layer) in EARTH_LAYERS.iter().enumerate() {
                let r = 0.5 * (dome.radii[i] + dome.radii[i + 1]);
                let color = if i == self.selected { t.stage } else { t.ink };
                Label::new(color).font(MEDIUM).center().draw(
                    frame,
                    dome.on_ray(r, 0.0),
                    layer.name,
                );
                if i > 0 && size.width > ROOM {
                    let mut depth = dome.on_ray(r, DEPTHS / r);
                    depth.y = depth.y.min(size.height - 12.0);
                    let (from, to) = layer.depth_km;
                    Label::new(color)
                        .center()
                        .draw(frame, depth, format!("{from} a {to} km"));
                }
            }
            Label::new(if self.selected == 0 { t.stage } else { t.soft }).draw(
                frame,
                Point::new(24.0, 18.0),
                "Espesores fuera de escala",
            );
        })]
    }
}
