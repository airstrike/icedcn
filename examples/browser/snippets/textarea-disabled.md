```rust
use icedcn::theme::alpha;
use icedcn::widget::{field, text, textarea};
use icedcn::{View, theme};

pub fn view<'a>() -> View<'a> {
    field(textarea("Type your message here."))
        .disabled(true)
        .label(
            text::label("Message").style(theme::text::Foreground + alpha(0.5)),
        )
        .into()
}
```
