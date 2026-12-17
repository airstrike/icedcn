```rust
use icedcn::widget::{field, switch};
use icedcn::{Horizontal, View};

fn sizes<'a, Message: Clone + 'a>() -> View<'a, Message> {
    field::group![
        field(switch().size(switch::Size::Sm))
            .orientation(Horizontal)
            .label("Small"),
        field(switch()).orientation(Horizontal).label("Default"),
    ]
    .width(160)
    .into()
}
```
