```rust
use icedcn::theme::alpha;
use icedcn::theme::text::Foreground;
use icedcn::widget::{field, switch};
use icedcn::{Horizontal, View};

fn unavailable<'a, Message: Clone + 'a>() -> View<'a, Message> {
    field(switch())
        .orientation(Horizontal)
        .label(field::label("Disabled").style(Foreground + alpha(0.5)))
        .disabled(true)
        .into()
}
```
