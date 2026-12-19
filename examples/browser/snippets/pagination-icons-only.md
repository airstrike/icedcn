```rust
use crate::icon;
use icedcn::widget::{field, pagination, row, select};
use icedcn::{Center, Horizontal, Shrink};

row![
    field(
        select(
            ["10", "25", "50", "100"].map(|count| select::item(count, count))
        )
        .default_value("25")
        .icon(icon::chevron_down)
        .width(80)
    )
    .label("Rows per page")
    .orientation(Horizontal)
    .width(Shrink),
    pagination![
        pagination::link(icon::chevron_left()).on_press(Message::Previous),
        pagination::link(icon::chevron_right()).on_press(Message::Next),
    ]
    .width(Shrink)
]
.align_y(Center)
.spacing(16)
```
