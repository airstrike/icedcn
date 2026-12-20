```rust
use crate::icon;
use icedcn::View;
use icedcn::widget::{avatar, image};

fn view(iced_logo: &image::Handle) -> View<'static> {
    avatar(iced_logo)
        .fallback("IC")
        .badge(icon::plus().size(8).line_height(1.0))
        .into()
}
```
