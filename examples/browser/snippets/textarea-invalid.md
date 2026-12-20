```rust
use icedcn::widget::{field, text, textarea};
use icedcn::{View, theme};

pub fn view<'a>() -> View<'a> {
    field(textarea("Type your message here.").style(textarea::Invalid))
        .label(text::label("Message").style(theme::text::Destructive))
        .description("Please enter a valid message.")
        .into()
}
```
