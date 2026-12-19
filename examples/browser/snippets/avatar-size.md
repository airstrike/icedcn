```rust
use icedcn::widget::row;
use icedcn::widget::{avatar, image};
use icedcn::{Center, View};

fn view(portrait: image::Handle) -> View<'static> {
    row![
        avatar(portrait.clone()).fallback("AT").size(avatar::Sm),
        avatar(portrait.clone()).fallback("AT"),
        avatar(portrait).fallback("AT").size(avatar::Lg),
    ]
    .spacing(8)
    .wrap()
    .align_y(Center)
    .into()
}
```
