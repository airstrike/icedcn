```rust
use icedcn::widget::avatar::badge;
use icedcn::widget::{Avatar, avatar, image};

fn view(hecrj: image::Handle) -> Avatar<'static> {
    avatar(hecrj)
        .fallback("HR")
        .badge(avatar::badge(avatar::dot()).style(badge::presence))
}
```
