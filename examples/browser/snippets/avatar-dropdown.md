```rust
use icedcn::Fill;
use icedcn::widget::{
    DropdownMenu, avatar, button, column, dropdown_menu, image, menu,
};

fn view<'a, Message: Clone + 'static>(
    portrait: &'a image::Handle,
) -> DropdownMenu<'a, Message> {
    dropdown_menu(
        move |menu| {
            menu.trigger(
                button(avatar(portrait).fallback("AT"))
                    .style(button::Ghost)
                    .square()
                    .rounded(),
            )
        },
        |_| {
            column![
                menu::item("Profile"),
                menu::item("Billing"),
                menu::item("Settings"),
                menu::separator(),
                menu::item("Log out").style(menu::Destructive),
            ]
            .width(Fill)
        },
    )
    .width(128)
}
```
