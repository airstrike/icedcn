```rust
use icedcn::widget::avatar::badge;
use icedcn::widget::{avatar, image, row};
use icedcn::{Center, View};

fn view(
    portrait: image::Handle,
    hecrj: image::Handle,
    iced_logo: image::Handle,
    window_width: f32,
) -> View<'static> {
    row![
        avatar(portrait.clone()).fallback("AT"),
        avatar(hecrj.clone())
            .fallback("HR")
            .badge(avatar::badge(avatar::dot()).style(badge::presence)),
        avatar::group![
            avatar(portrait).fallback("AT"),
            avatar(hecrj).fallback("HR"),
            avatar(iced_logo).fallback("IC"),
        ]
        .count("+3"),
    ]
    .spacing(if window_width >= 768.0 { 48 } else { 24 })
    .wrap()
    .align_y(Center)
    .into()
}
```
