```rust
use icedcn::widget::{field, switch};
use icedcn::{Horizontal, View};

fn sharing<'a, Message: Clone + 'a>() -> View<'a, Message> {
    field(switch())
        .orientation(Horizontal)
        .control_last()
        .label("Share across devices")
        .description(
            "Focus is shared across devices, and turns off when you \
                      leave the app.",
        )
        .width(384)
        .into()
}
```
