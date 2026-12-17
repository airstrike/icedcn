## Usage

Use `.default_value(..)` to let the group own its selection. Use `.value(..)` and `.on_value_change(..)` when another part of your app needs the selected value.

```rust
use icedcn::widget::{field, radio_group};
use icedcn::{Horizontal, View};

fn delivery<'a, Message: Clone + 'static>(
    value: String,
    changed: impl Fn(String) -> Message + 'a,
) -> View<'a, Message> {
    radio_group(|g| {
        field::group(["Email", "SMS"].map(|name| {
            field(g.item(name)).orientation(Horizontal).label(name)
        }))
        .spacing(8)
    })
    .value(value)
    .on_value_change(changed)
    .into()
}
```
