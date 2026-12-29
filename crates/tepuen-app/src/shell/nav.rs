use iced::widget::{button, column, container, row, space, text};
use iced::{Center, Element, Fill};

use crate::theme::{self, AppTheme, BODY, MEDIUM, SANS, SEMIBOLD, SMALL, WORDMARK};
use crate::{App, Message, Section};

pub fn view(app: &App) -> Element<'_, Message> {
    let t = app.tokens();
    let sections = Section::ALL.into_iter().map(|s| {
        let active = app.section == s;
        let mark = if active {
            t.accent
        } else {
            iced::Color::TRANSPARENT
        };
        button(
            row![
                container(space::vertical())
                    .width(3)
                    .height(18)
                    .style(theme::fill(mark)),
                text(s.label())
                    .size(BODY)
                    .font(if active { MEDIUM } else { SANS }),
            ]
            .spacing(11)
            .align_y(Center),
        )
        .padding([9, 8])
        .width(Fill)
        .style(theme::nav_button(t, active))
        .on_press(Message::Open(s))
        .into()
    });
    let quiet = |label: &'static str, message| {
        button(text(label).size(SMALL))
            .padding([7, 22])
            .width(Fill)
            .style(theme::quiet_button(t))
            .on_press(message)
    };

    container(
        column![
            container(text("Tepuen-D").size(WORDMARK).font(SEMIBOLD)).padding([0, 22]),
            space::vertical().height(24),
            column(sections).spacing(2),
            space::vertical(),
            quiet("Presentar (F5)", Message::Present(true)),
            quiet(
                match app.theme {
                    AppTheme::Light => "Cambiar a oscuro",
                    AppTheme::Dark => "Cambiar a claro",
                },
                Message::ToggleTheme,
            ),
        ]
        .height(Fill),
    )
    .padding([20, 10])
    .width(200)
    .style(theme::fill(t.bg))
    .into()
}
