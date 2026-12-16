```rust
use iced::widget::image;
use icedcn::widget::avatar::badge;
use icedcn::widget::{Avatar, avatar};

fn view(hecrj: image::Handle) -> Avatar<'static> {
    avatar::badge(avatar(hecrj).fallback("HR"), avatar::dot())
        .badge_style(badge::presence)
}
```
