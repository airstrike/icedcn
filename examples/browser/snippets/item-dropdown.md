```rust
use crate::icon;
use iced::widget::image;
use icedcn::widget::{avatar, button, dropdown_menu, item, menu};

fn people() -> [(&'static str, &'static str, image::Handle); 3] {
    [
        ("Alex Chen", "alex@example.com", alex_handle()),
        (
            "maxleiter",
            "maxleiter@example.com",
            maxleiter_handle(),
        ),
        (
            "evilrabbit",
            "evilrabbit@example.com",
            evilrabbit_handle(),
        ),
    ]
}

dropdown_menu(
    |m| {
        m.trigger(
            button!["Select", icon::chevron_down()].style(button::Outline),
        )
    },
    |_| {
        menu::group(people().map(|(name, email, portrait)| {
            menu::item(
                item![
                    item::media(
                        avatar(Some(portrait))
                            .fallback(&name[..1])
                            .size(26.0),
                    ),
                    item::content![
                        item::title(name),
                        item::description(email),
                    ]
                    .spacing(0),
                ]
                .size(item::Size::Xs),
            )
            .into()
        }))
    },
)
.width(192)
.align(dropdown_menu::Align::End)
```
