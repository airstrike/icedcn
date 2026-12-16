//! Account access card.

use iced::Fill;
use icedcn::widget::{button, column, field, input, item};
use icedcn::{Theme, card};

use crate::{Message, icon};

pub fn view() -> iced::Element<'static, Message, Theme> {
    let email = field::field(input("").default_value("artist@studio.inc").width(Fill))
        .label("Email Address")
        .width(Fill);

    let password = field::field(input("").default_value("***********").width(Fill))
        .label("Current Password")
        .width(Fill);

    let danger = item![
        item::media(icon::circle_help().size(16)).style(item::Icon),
        item::content![
            item::title("Danger Zone"),
            item::description("Archive account and remove catalog"),
        ],
        icon::arrow_right().size(16),
    ]
    .style(item::Muted);

    card::card(
        column![
            card::header("Account Access")
                .description("Update your credentials or re-authenticate."),
            card::content(column![email, password].spacing(16).width(Fill)),
            card::footer(
                column![
                    button("Update Security")
                        .width(Fill)
                        .on_press(Message::Noop),
                    danger,
                ]
                .spacing(16)
                .width(Fill)
            ),
        ]
        .spacing(16)
        .padding(iced::Padding::ZERO.top(16.0))
        .width(Fill),
    )
    .gap(0)
    .padding(0)
    .width(Fill)
    .into()
}
