```rust
use iced::widget::image;
use icedcn::widget::{Avatar, avatar};

fn view(portrait: image::Handle) -> Avatar<'static> {
    avatar(portrait).fallback("AT")
}
```
