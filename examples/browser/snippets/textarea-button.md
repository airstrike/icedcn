```rust
use icedcn::widget::{button, column, textarea};
use icedcn::{Fill, View};

pub fn view<'a>() -> View<'a> {
    column![
        textarea("Type your message here."),
        button("Send message").width(Fill),
    ]
    .spacing(8)
    .width(Fill)
    .into()
}
```
