```rust
use icedcn::widget::{Avatar, avatar, image};

fn view(portrait: &image::Handle) -> Avatar<'static> {
    avatar(portrait).fallback("AT")
}
```
