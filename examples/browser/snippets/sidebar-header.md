```rust
use icedcn::widget::{dropdown_menu, menu, sidebar};
use icedcn::{Fill, View};

pub fn workspace_header<'a>() -> View<'a> {
    let switcher = dropdown_menu(
        |m| m.trigger(sidebar::menu::button("Select Workspace")),
        |_| menu::group![menu::item("Acme Inc")],
    )
    .align(dropdown_menu::Align::Start)
    .width(240);

    sidebar::floating(sidebar::header([switcher]))
        .width(sidebar::WIDTH)
        .height(Fill)
        .into()
}
```
