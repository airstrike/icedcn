```rust
use icedcn::Horizontal;
use icedcn::View;
use icedcn::widget::{field, switch};

fn authentication<'a, Message: Clone + 'a>() -> View<'a, Message> {
    field(switch())
        .orientation(Horizontal)
        .control_last()
        .label("Multi-factor authentication")
        .into()
}
```
