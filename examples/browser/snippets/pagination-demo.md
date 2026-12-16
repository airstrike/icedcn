```rust
use crate::icon;
use icedcn::widget::pagination;

pagination![
    pagination::previous()
        .icon(icon::chevron_left())
        .on_press(Message::Previous),
    pagination::link("1").on_press(Message::Page(1)),
    pagination::link("2").active(true),
    pagination::link("3").on_press(Message::Page(3)),
    pagination::ellipsis().icon(icon::ellipsis()),
    pagination::next()
        .icon(icon::chevron_right())
        .on_press(Message::Next),
]
```
