```rust
use icedcn::View;
use icedcn::widget::{field, textarea};

fn feedback<'a, Message: Clone + 'a>() -> View<'a, Message> {
    field(textarea("Your feedback helps us improve..."))
        .label("Feedback")
        .description("Share your thoughts about our service.")
        .width(320)
        .into()
}
```
