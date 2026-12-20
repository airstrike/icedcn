```rust
use icedcn::widget::{field, switch};
use icedcn::{Horizontal, View};

fn authentication<'a, Message: Clone + 'a>() -> View<'a, Message> {
    field(switch())
        .orientation(Horizontal)
        .control_last()
        .label("Multi-factor authentication")
        .into()
}
```
