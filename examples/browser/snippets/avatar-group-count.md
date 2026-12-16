```rust
use iced::widget::image;
use icedcn::View;
use icedcn::widget::avatar;

fn view(
    portrait: image::Handle,
    hecrj: image::Handle,
    iced_logo: image::Handle,
) -> View<'static> {
    avatar::group![
        avatar(portrait).fallback("AT"),
        avatar(hecrj).fallback("HR"),
        avatar(iced_logo).fallback("IC"),
    ]
    .count("+3")
    .into()
}
```
