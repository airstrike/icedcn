```rust
use iced::widget::image;
use icedcn::View;
use icedcn::widget::avatar;
use icedcn::widget::row;

fn view(portrait: image::Handle) -> View<'static> {
    row![
        avatar(portrait.clone()).fallback("AT").size(avatar::Sm),
        avatar(portrait.clone()).fallback("AT"),
        avatar(portrait).fallback("AT").size(avatar::Lg),
    ]
    .spacing(8)
    .wrap()
    .align_y(iced::Center)
    .into()
}
```
