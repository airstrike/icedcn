```rust
use crate::icon;
use icedcn::View;
use icedcn::widget::{avatar, image};

fn view(iced_logo: image::Handle) -> View<'static> {
    avatar::badge(
        avatar(iced_logo).fallback("IC"),
        icon::plus().size(8).line_height(1.0),
    )
    .into()
}
```
