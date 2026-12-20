```rust
use icedcn::View;
use icedcn::widget::{button, dropdown_menu, menu};

pub fn view<'a>(selected: &'static str) -> View<'a, &'static str> {
    dropdown_menu(
        |m| m.trigger(button("Open").style(button::Outline)),
        move |_| {
            menu::group![
                menu::label("Panel Position"),
                menu::item::radio("Top", "top", Some(selected), |v| v),
                menu::item::radio("Bottom", "bottom", Some(selected), |v| v),
                menu::item::radio("Right", "right", Some(selected), |v| v),
            ]
        },
    )
    .width(128)
    .into()
}
```

Initialize the application value to `"bottom"`. Keep the value this menu publishes when an item is selected.
