```rust
use icedcn::View;
use icedcn::widget::{collapsible, sidebar};

pub fn help<'a>() -> View<'a> {
    let group = collapsible(|c| {
        let links =
            ["Support", "Feedback"].map(|name| sidebar::menu_button(name));
        sidebar::group([
            c.trigger(sidebar::menu_button("Help")).into(),
            c.content(sidebar::menu(links)),
        ])
    })
    .width(iced::Fill)
    .default_open(true);

    sidebar::floating(group)
        .width(sidebar::WIDTH)
        .height(iced::Fill)
        .into()
}
```
