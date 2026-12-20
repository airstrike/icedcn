### Text

```api
/// Creates a bordered, muted label for a group. The content can be text or a
/// custom label.
button::group::text(content: impl Into<View>) -> group::Text
```

```rust
use icedcn::widget::button::group;
use icedcn::{
    View,
    widget::{button, input, text},
};

pub fn actions<'a>() -> View<'a> {
    button::group![group::text("Text"), button("Button")].into()
}

pub fn custom_label<'a>() -> View<'a> {
    button::group![
        group::text(text::label("Name")),
        input("Type something here...").width(192),
    ]
    .into()
}
```
