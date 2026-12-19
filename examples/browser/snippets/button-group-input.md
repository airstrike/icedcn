```rust
use crate::icon;
use icedcn::widget::{button, input};
use icedcn::{Fill, View};

pub fn view<'a>() -> View<'a> {
    button::group![
        input("Search...").width(Fill),
        button(icon::search().size(16).line_height(1.0)).style(button::Outline)
    ]
    .width(Fill.max(240.))
    .into()
}
```
