use iced::widget::canvas::{self, Frame, Geometry, Path};
use iced::widget::{Row, button, canvas as canvas_widget, container, row, slider, text};
use iced::{
    Center, Color, Element, Fill, Length, Point, Rectangle, Renderer, Shrink, Size, Theme, mouse,
};
use puentes_core::{BATCH_DURATION_S, TmdMode};

use crate::canvas::draw;
use crate::theme::{self, MEDIUM, SMALL};
use crate::views::soils::Surface;
use crate::views::waves::Tab;
use crate::widgets::{num, segmented};
use crate::{App, Message, Section};

struct PlayIcon {
    playing: bool,
    color: Color,
}

impl<M> canvas::Program<M> for PlayIcon {
    type State = ();

    fn draw(
        &self,
        _: &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let path = if self.playing {
            Path::new(|b| {
                b.rectangle(Point::new(3.0, 2.0), Size::new(3.5, 12.0));
                b.rectangle(Point::new(9.5, 2.0), Size::new(3.5, 12.0));
            })
        } else {
            draw::polygon(&[
                Point::new(4.0, 1.5),
                Point::new(14.0, 8.0),
                Point::new(4.0, 14.5),
            ])
        };
        frame.fill(&path, self.color);
        vec![frame.into_geometry()]
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let mut bar = match app.section {
        Section::Bridge | Section::Compare => transport(app, true),
        Section::Waves if !app.tab.moves() => row![
            text(if app.presenting {
                ""
            } else if app.tab == Tab::Layers {
                "Elige una capa en el corte para resaltarla en la tabla."
            } else {
                "Mueve los controles de la derecha para desplazar el punto."
            })
            .size(SMALL)
            .color(t.soft)
            .width(Fill)
        ],
        Section::Waves | Section::Soils => transport(app, false),
        Section::Study => row![crate::views::study::record_bar(app)],
    }
    .spacing(16)
    .align_y(Center);
    if app.presenting {
        // The inspector is hidden, so the one choice worth making in front of people comes here.
        bar = match app.section {
            Section::Bridge => bar.push(segmented(
                t,
                &TmdMode::ALL.map(|m| (m, m.label())),
                app.mode,
                Shrink,
                Message::SetMode,
            )),
            Section::Soils => bar.push(surface_choice(app, Shrink)),
            _ => bar,
        }
        .push(
            button(text("Salir (Esc)").size(SMALL))
                .padding([7, 10])
                .style(theme::quiet_button(t))
                .on_press(Message::Present(false)),
        );
    }
    container(bar)
        .padding([12, 24])
        .height(64)
        .align_y(Center)
        .into()
}

pub fn surface_choice(app: &App, width: Length) -> Element<'_, Message> {
    segmented(
        app.tokens(),
        &[(Surface::Love, "Love"), (Surface::Rayleigh, "Rayleigh")],
        app.surface,
        width,
        Message::SetSurface,
    )
}

/// Play button and speeds. A steady wave has no beginning or end, so it gets no slider, only a
/// note when it is shown slower than it really is.
fn transport(app: &App, event: bool) -> Row<'_, Message> {
    let t = app.tokens();
    let p = &app.playback;
    let play = button(
        canvas_widget(PlayIcon {
            playing: p.playing,
            color: t.on_accent,
        })
        .width(16)
        .height(16),
    )
    .padding([10, 14])
    .style(theme::primary_button(t))
    .on_press(Message::TogglePlay);
    let bar = if event {
        row![
            play,
            slider(0.0..=BATCH_DURATION_S, p.time, Message::Seek)
                .step(0.01)
                .width(Fill)
                .style(theme::slider_style(t)),
            text(format!("{} s", num(p.time, 1)))
                .size(SMALL)
                .font(MEDIUM)
                .width(48),
        ]
    } else {
        let slowdown = app.slowdown() / p.speed;
        let note = if slowdown > 1.05 {
            format!(
                "Cámara lenta, {} veces más despacio",
                num(slowdown, if slowdown < 10.0 { 1 } else { 0 })
            )
        } else {
            "A la velocidad de la onda real".to_string()
        };
        row![play, text(note).size(SMALL).color(t.soft).width(Fill)]
    };
    bar.push(segmented(
        t,
        &[(0.25, "0,25×"), (0.5, "0,5×"), (1.0, "1×")],
        p.speed,
        Shrink,
        Message::SetSpeed,
    ))
}
