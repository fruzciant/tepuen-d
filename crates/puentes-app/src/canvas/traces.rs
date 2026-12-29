//! Three synchronized records over the whole event. Dragging on them moves the playback.
use iced::widget::canvas::{self, Action, Cache, Event, Geometry, Path};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, mouse};
use puentes_core::{BATCH_DURATION_S, BatchComparison, TmdMode, sample_at};

use super::draw::{self, Label, dashed, line};
use crate::Message;
use crate::theme::{MEDIUM, Tokens, alpha};
use crate::widgets::{length_unit, num};

const GUTTER: f32 = 132.0;
const RIGHT: f32 = 24.0;
const AXIS: f32 = 26.0;
const TOP: f32 = 10.0;

pub struct Traces<'a> {
    pub tokens: Tokens,
    pub batch: &'a BatchComparison,
    pub mode: TmdMode,
    pub time: f64,
    pub cache: &'a Cache,
}

struct Row<'a> {
    name: &'static str,
    series: Option<&'a [f64]>,
    reference: Option<&'a [f64]>,
    color: Color,
}

impl Traces<'_> {
    /// The mass only gets a row when there is one to follow.
    fn rows(&self) -> Vec<Row<'_>> {
        let run = self.batch.trajectory(self.mode);
        let color = self.tokens.mode(self.mode);
        let controlled = self.mode != TmdMode::None;
        let mut rows = vec![
            Row {
                name: "Suelo",
                series: Some(&self.batch.accel),
                reference: None,
                color: self.tokens.ink,
            },
            Row {
                name: "Puente",
                series: run.map(|r| r.xs.as_slice()),
                reference: controlled.then_some(self.batch.none.xs.as_slice()),
                color,
            },
        ];
        if let Some(run) = run.filter(|_| controlled) {
            rows.push(Row {
                name: "Masa",
                series: Some(&run.xd),
                reference: None,
                color,
            });
        }
        rows
    }

    fn points(
        series: &[f64],
        size: Size,
        (row, rows): (usize, usize),
        max: f64,
        until: f64,
    ) -> Vec<Point> {
        let (w, h) = plot(size, rows);
        let mid = TOP + h * (row as f32 + 0.5);
        let n = (w / 2.5) as usize;
        let last = until / BATCH_DURATION_S * n as f64;
        let at = |i: f64| {
            let f = i / n as f64;
            let v = sample_at(series, f * BATCH_DURATION_S) / max;
            Point::new(GUTTER + w * f as f32, mid - v as f32 * h * 0.42)
        };
        let mut points: Vec<_> = (0..=last as usize).map(|i| at(i as f64)).collect();
        points.push(at(last));
        points
    }
}

/// Whether the user is dragging the playhead.
#[derive(Debug, Default)]
pub struct Scrub(bool);

/// Moves the playback while dragging over a plot that spans the whole event between `margins`.
pub fn scrub(
    dragging: &mut Scrub,
    event: &Event,
    bounds: Rectangle,
    cursor: mouse::Cursor,
    (left, right): (f32, f32),
) -> Option<Action<Message>> {
    let Event::Mouse(event) = event else {
        return None;
    };
    let seek = |x: f32| {
        let f = (x - left) / (bounds.width - left - right).max(10.0);
        Action::publish(Message::Seek(f as f64 * BATCH_DURATION_S)).and_capture()
    };
    match event {
        mouse::Event::ButtonPressed(mouse::Button::Left) => {
            let at = cursor.position_in(bounds)?;
            (at.x >= left - 8.0).then(|| {
                dragging.0 = true;
                seek(at.x)
            })
        }
        mouse::Event::CursorMoved { .. } if dragging.0 => {
            Some(seek(cursor.position_from(bounds.position())?.x))
        }
        mouse::Event::ButtonReleased(mouse::Button::Left) => {
            dragging.0 = false;
            None
        }
        _ => None,
    }
}

pub fn scrub_cursor(
    dragging: &Scrub,
    bounds: Rectangle,
    cursor: mouse::Cursor,
    left: f32,
) -> mouse::Interaction {
    match cursor.position_in(bounds) {
        _ if dragging.0 => mouse::Interaction::ResizingHorizontally,
        Some(p) if p.x >= left => mouse::Interaction::ResizingHorizontally,
        _ => mouse::Interaction::default(),
    }
}

/// Width of the plot and height of one row.
fn plot(size: Size, rows: usize) -> (f32, f32) {
    (
        (size.width - GUTTER - RIGHT).max(10.0),
        (size.height - AXIS - TOP).max(30.0) / rows as f32,
    )
}

fn peak(row: &Row) -> f64 {
    row.series
        .into_iter()
        .chain(row.reference)
        .flatten()
        .fold(1e-12, |m, v| v.abs().max(m))
}

impl canvas::Program<Message> for Traces<'_> {
    type State = Scrub;

    fn update(
        &self,
        state: &mut Scrub,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        scrub(state, event, bounds, cursor, (GUTTER, RIGHT))
    }

    fn mouse_interaction(
        &self,
        state: &Scrub,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        scrub_cursor(state, bounds, cursor, GUTTER)
    }

    fn draw(
        &self,
        _: &Scrub,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let t = self.tokens;
        let size = bounds.size();
        let rows = self.rows();
        let n = rows.len();
        let (w, h) = plot(size, n);
        let bottom = TOP + h * n as f32;

        let still = self.cache.draw(renderer, size, |frame| {
            for s in (0..=BATCH_DURATION_S as usize).step_by(2) {
                let x = GUTTER + w * s as f32 / BATCH_DURATION_S as f32;
                draw::segment(
                    frame,
                    Point::new(x, 0.0),
                    Point::new(x, bottom),
                    line(alpha(t.line, 0.6), 1.0),
                );
                Label::new(t.soft).center().draw(
                    frame,
                    Point::new(x, bottom + 13.0),
                    format!("{s} s"),
                );
            }
            for (i, row) in rows.iter().enumerate() {
                let mid = TOP + h * (i as f32 + 0.5);
                draw::segment(
                    frame,
                    Point::new(GUTTER, mid),
                    Point::new(GUTTER + w, mid),
                    line(t.line, 1.0),
                );
                Label::new(t.ink)
                    .font(MEDIUM)
                    .draw(frame, Point::new(24.0, mid - 9.0), row.name);
                let max = peak(row);
                if let Some(r) = row.reference {
                    let points = Self::points(r, size, (i, n), max, BATCH_DURATION_S);
                    draw::polyline(frame, &points, dashed(t.none, 1.2));
                }
                if let Some(s) = row.series {
                    let points = Self::points(s, size, (i, n), max, BATCH_DURATION_S);
                    draw::polyline(frame, &points, line(alpha(row.color, 0.45), 1.5));
                }
            }
        });

        let live = draw::live(renderer, size, |frame| {
            let x = GUTTER + w * (self.time / BATCH_DURATION_S) as f32;
            draw::segment(
                frame,
                Point::new(x, 0.0),
                Point::new(x, bottom),
                line(t.ink, 1.0),
            );
            for (i, row) in rows.iter().enumerate() {
                let mid = TOP + h * (i as f32 + 0.5);
                let Some(s) = row.series else {
                    Label::new(t.soft).draw(frame, Point::new(24.0, mid + 9.0), "Inestable");
                    continue;
                };
                let points = Self::points(s, size, (i, n), peak(row), self.time);
                draw::polyline(frame, &points, line(row.color, 2.0));
                if let Some(p) = points.last() {
                    frame.fill(&Path::circle(*p, 4.0), row.color);
                }
                let now = sample_at(s, self.time);
                let value = if i == 0 {
                    format!("{} m/s²", num(now, 2))
                } else {
                    {
                        let (factor, unit) = length_unit(peak(row));
                        let decimals = if unit == "mm" && peak(row) < 0.01 {
                            2
                        } else {
                            1
                        };
                        format!("{} {unit}", num(now * factor, decimals))
                    }
                };
                Label::new(t.soft).draw(frame, Point::new(24.0, mid + 9.0), value);
            }
        });
        vec![still, live]
    }
}
