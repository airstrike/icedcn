```rust
use iced::Fill;
use icedcn::theme::container::Transparent;
use icedcn::theme::{Token, border};
use icedcn::widget::{column, container, context_menu, menu, text};
use icedcn::{View, radius};

#[derive(Debug, Clone)]
enum Message {
    Bookmarks(bool),
    FullUrls(bool),
    Person(&'static str),
}

fn view<'a>(
    bookmarks: bool,
    full_urls: bool,
    person: &'static str,
) -> View<'a, Message> {
    // `bookmarks`, `full_urls` and `person` live in your state.
    context_menu(
        |_| area(),
        move |_| {
            column![
                menu::group![
                    menu::item("Back").shortcut("⌘["),
                    menu::item("Forward").shortcut("⌘]").disabled(true),
                    menu::item("Reload").shortcut("⌘R"),
                    menu::sub![
                        "More Tools",
                        menu::item("Save Page..."),
                        menu::item("Create Shortcut..."),
                        menu::item("Name Window..."),
                        menu::separator(),
                        menu::item("Developer Tools"),
                        menu::separator(),
                        menu::item("Delete").style(menu::Destructive),
                    ],
                ],
                menu::separator(),
                menu::group![
                    menu::checkbox_item(
                        "Show Bookmarks",
                        bookmarks,
                        Message::Bookmarks
                    ),
                    menu::checkbox_item(
                        "Show Full URLs",
                        full_urls,
                        Message::FullUrls
                    ),
                ],
                menu::separator(),
                menu::group![
                    menu::label("People"),
                    menu::radio_item(
                        "Pedro Duarte",
                        "pedro",
                        Some(person),
                        Message::Person
                    ),
                    menu::radio_item(
                        "Colm Tuite",
                        "colm",
                        Some(person),
                        Message::Person
                    ),
                ],
            ]
            .width(Fill)
        },
    )
    .width(192)
    .into()
}

/// The area that responds to a secondary click.
fn area<'a, Message: 'a>() -> View<'a, Message> {
    container(text("Right click here"))
        .center(Fill)
        .width(320)
        .height(180)
        .style(
            Transparent
                + border::width(1.)
                + border::color(Token::Border)
                + radius(radius::XL),
        )
        .into()
}
```
