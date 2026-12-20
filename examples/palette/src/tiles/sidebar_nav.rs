//! Sidebar nav card.

use iced::Fill;
use icedcn::widget::sidebar::menu;
use icedcn::widget::{column, row, sidebar, text};
use icedcn::{Theme, View, card};

use crate::{Message, State, icon};

pub fn view(_state: &State) -> iced::Element<'static, Message, Theme> {
    row![
        nav_card([
            group(
                "Overview",
                [
                    nav_item("Dashboard", icon::square().size(16).into(), true),
                    nav_item("Transactions", icon::arrow_right().size(16).into(), false),
                    nav_item("Investments", icon::chevron_up().size(16).into(), false),
                ],
            ),
            sidebar::separator().into(),
            group(
                "Planning",
                [
                    nav_item("Goals", icon::circle().size(16).into(), false),
                    nav_item("Budget", icon::square().size(16).into(), false),
                    nav_item("Reports", icon::menu().size(16).into(), false),
                    nav_item("Documents", icon::archive().size(16).into(), false),
                ],
            ),
        ]),
        nav_card([
            group(
                "Account",
                [
                    nav_item("Profile", icon::circle().size(16).into(), false),
                    nav_item("Billing", icon::square().size(16).into(), true),
                    nav_item("Notifications", icon::circle_help().size(16).into(), false),
                    nav_item("Security", icon::check().size(16).into(), false),
                ],
            ),
            sidebar::separator().into(),
            group(
                "Support",
                [
                    nav_item("Help Center", icon::circle_help().size(16).into(), false),
                    nav_item("Contact Us", icon::ellipsis().size(16).into(), false),
                    nav_item("Status", icon::refresh_cw().size(16).into(), false),
                ],
            ),
        ]),
    ]
    .spacing(24)
    .width(Fill)
    .into()
}

fn nav_card<const N: usize>(children: [View<'static, Message>; N]) -> View<'static, Message> {
    card::card(column(children).spacing(0).width(Fill))
        .gap(0)
        .padding(0)
        .width(Fill)
        .into()
}

fn group<const N: usize>(
    label: &'static str,
    items: [View<'static, Message>; N],
) -> View<'static, Message> {
    use icedcn::widget::sidebar::group;

    sidebar::group([
        View::from(group::label(label)),
        group::content(items).into(),
    ])
    .into()
}

fn nav_item(
    label: &'static str,
    icon: View<'static, Message>,
    active: bool,
) -> View<'static, Message> {
    let content = row![icon, text::small(label)].spacing(8).width(Fill);
    let button = menu::button(content).active(active).on_press(Message::Noop);

    menu::item([button]).into()
}
