```rust
use crate::icon;
use icedcn::Size;
use icedcn::widget::{button, item};

item![
    item::media(icon::shield_alert()).style(item::Icon),
    item::content![
        item::title("Security Alert"),
        item::description("New login detected from unknown device."),
    ],
    item::actions([button("Review")
        .size(Size::Sm)
        .style(button::Outline)]),
]
.style(item::Outline)
```
