```rust
use icedcn::widget::{field, switch};
use icedcn::{Horizontal, View};

fn airplane_mode<'a, Message: Clone + 'a>() -> View<'a, Message> {
    field(switch())
        .orientation(Horizontal)
        .label("Airplane Mode")
        .into()
}
```
