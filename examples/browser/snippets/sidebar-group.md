```rust
use icedcn::widget::{collapsible, sidebar};
use icedcn::{Fill, View};

pub fn help<'a>() -> View<'a> {
    let group = collapsible(|c| {
        let links =
            ["Support", "Feedback"].map(|name| sidebar::menu::button(name));
        sidebar::group([
            c.trigger(sidebar::menu::button("Help")).into(),
            c.content(sidebar::menu(links)),
        ])
    })
    .width(Fill)
    .default_open(true);

    sidebar::floating(group)
        .width(sidebar::WIDTH)
        .height(Fill)
        .into()
}
```
