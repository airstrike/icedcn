```rust
use iced::Shrink;
use icedcn::widget::{field, radio_group, text};
use icedcn::{Horizontal, View};

fn density<'a, Message: Clone + 'static>() -> View<'a, Message> {
    radio_group(|g| {
        field::group(["Default", "Comfortable", "Compact"].map(|name| {
            field(g.item(name))
                .orientation(Horizontal)
                .label(text::label(name))
        }))
        .spacing(8)
        .width(Shrink)
    })
    .default_value("Comfortable")
    .into()
}
```
