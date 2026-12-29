//! Small building blocks shared by the shell and the views.
use iced::widget::canvas::{self as cv, Geometry, Path};
use iced::widget::{Column, button, canvas, column, container, row, rule, slider, space, text};
use iced::{
    Bottom, Center, Color, Element, Fill, Length, Point, Rectangle, Renderer, Size, Theme, mouse,
};

use crate::Message;
use crate::canvas::draw::{self, line};
use crate::theme::{self, BODY, HEADING, MEDIUM, RESULT, SMALL, Tokens};

/// Number with a decimal comma and a true minus sign.
pub fn num(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}").replace('.', ",");
    match s.strip_prefix('-') {
        Some(rest) if rest.chars().any(|c| c.is_ascii_digit() && c != '0') => format!("−{rest}"),
        Some(rest) => rest.to_string(),
        None => s,
    }
}

/// Factor and name of the unit that suits a length, to keep a whole series in one unit.
pub fn length_unit(m: f64) -> (f64, &'static str) {
    match m.abs() {
        a if a >= 1.0 => (1.0, "m"),
        a if a >= 0.1 => (1e2, "cm"),
        a if a >= 1e-4 || a == 0.0 => (1e3, "mm"),
        a if a >= 1e-6 => (1e6, "µm"),
        _ => (1e9, "nm"),
    }
}

/// Displacement in the unit that reads best at its size.
pub fn length(m: f64) -> String {
    let (factor, unit) = length_unit(m);
    let decimals = match unit {
        "m" => 2,
        "mm" if m.abs() < 0.01 => 2,
        "nm" => 0,
        _ => 1,
    };
    format!("{} {unit}", num(m * factor, decimals))
}

/// Distance on the scale of the ground, from meters to thousands of kilometers.
pub fn distance(m: f64) -> String {
    match m {
        m if m >= 1e4 => format!("{} km", num(m / 1e3, 1)),
        m if m >= 1e3 => format!("{} km", num(m / 1e3, 2)),
        m if m >= 100.0 => format!("{} m", num(m, 0)),
        m => format!("{} m", num(m, 1)),
    }
}

/// Scientific notation, for energies that span many orders of magnitude.
pub fn sci(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    let mut e = v.abs().log10().floor() as i32;
    let mut m = num(v / 10f64.powi(e), 1);
    if m.ends_with("10,0") {
        e += 1;
        m = num(v / 10f64.powi(e), 1);
    }
    let exponent: String = e
        .to_string()
        .chars()
        .map(|c| match c {
            '-' => '⁻',
            c => ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - '0' as usize],
        })
        .collect();
    format!("{m} × 10{exponent}")
}

pub fn divider<'a>(t: Tokens) -> Element<'a, Message> {
    rule::horizontal(1)
        .style(move |_| rule::Style {
            color: t.line,
            radius: 0.0.into(),
            fill_mode: rule::FillMode::Full,
            snap: true,
        })
        .into()
}

pub fn group<'a>(title: &'a str, items: Vec<Element<'a, Message>>) -> Column<'a, Message> {
    column![text(title).size(BODY).font(theme::SEMIBOLD)]
        .extend(items)
        .spacing(14)
}

pub struct Param<'a> {
    pub label: &'a str,
    pub value: f64,
    pub range: (f64, f64),
    pub step: f64,
    pub shown: String,
}

pub fn param<'a>(
    t: Tokens,
    p: Param<'a>,
    on_change: impl Fn(f64) -> Message + 'a,
) -> Element<'a, Message> {
    column![
        row![
            text(p.label).size(SMALL).color(t.soft),
            space::horizontal(),
            text(p.shown).size(SMALL).font(MEDIUM),
        ],
        slider(p.range.0..=p.range.1, p.value, on_change)
            .step(p.step)
            .style(theme::slider_style(t)),
    ]
    .spacing(4)
    .into()
}

/// Connected toggle for a small set of exclusive options.
pub fn segmented<'a, T: Copy + PartialEq>(
    t: Tokens,
    options: &[(T, &'a str)],
    selected: T,
    width: Length,
    on_select: impl Fn(T) -> Message,
) -> Element<'a, Message> {
    let items = options.iter().map(|&(value, label)| {
        let active = value == selected;
        button(
            text(label)
                .size(SMALL)
                .font(if active { MEDIUM } else { theme::SANS })
                .align_x(Center)
                .width(if width == Fill { Fill } else { Length::Shrink }),
        )
        .padding([5, 10])
        .width(if width == Fill { Fill } else { Length::Shrink })
        .style(theme::segment(t, active))
        .on_press(on_select(value))
        .into()
    });
    container(row(items).spacing(2))
        .padding(2)
        .width(width)
        .style(move |_| {
            container::Style::default().border(iced::Border {
                color: t.control,
                width: 1.0,
                radius: theme::RADIUS.into(),
            })
        })
        .into()
}

/// The answer of a section, before any chart: a large figure, what it means and the detail.
pub fn headline<'a>(
    t: Tokens,
    figure: String,
    color: Color,
    claim: &'a str,
    detail: String,
    warning: bool,
) -> Element<'a, Message> {
    container(
        column![
            row![
                warning.then(|| canvas(Warning(t.accent)).width(46).height(44)),
                text(figure)
                    .size(RESULT)
                    .font(theme::SEMIBOLD)
                    .color(color)
                    .line_height(1.0),
                text(claim).size(HEADING).font(MEDIUM),
            ]
            .spacing(12)
            .align_y(Bottom),
            text(detail).size(BODY).color(t.soft),
        ]
        .spacing(8),
    )
    .padding(iced::Padding {
        top: 20.0,
        right: 24.0,
        bottom: 12.0,
        left: 24.0,
    })
    .width(Fill)
    .into()
}

/// Label on the left and its value on the right.
pub fn fact<'a>(t: Tokens, label: &'a str, value: String) -> Element<'a, Message> {
    row![
        text(label).size(SMALL).color(t.soft),
        space::horizontal(),
        text(value).size(SMALL).font(MEDIUM),
    ]
    .into()
}

/// Warning triangle, so an error never relies on color alone.
struct Warning(Color);

impl<M> cv::Program<M> for Warning {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = cv::Frame::new(renderer, bounds.size());
        let Size {
            width: w,
            height: h,
        } = bounds.size();
        let triangle = [
            Point::new(w / 2.0, 4.0),
            Point::new(w - 3.0, h - 4.0),
            Point::new(3.0, h - 4.0),
        ];
        frame.stroke(&draw::polygon(&triangle), line(self.0, 3.5));
        draw::segment(
            &mut frame,
            Point::new(w / 2.0, h * 0.4),
            Point::new(w / 2.0, h * 0.63),
            line(self.0, 3.5),
        );
        frame.fill(&Path::circle(Point::new(w / 2.0, h * 0.77), 2.3), self.0);
        vec![frame.into_geometry()]
    }
}
