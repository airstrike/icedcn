```rust
use icedcn::View;
use icedcn::widget::{button, tooltip};

pub fn view<'a>() -> View<'a> {
    tooltip(button("Hover").style(button::Outline), "Add to library").into()
}
```
