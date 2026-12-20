### Avatar

```api
/// A handle shows the image; `None` shows the fallback.
avatar(image: impl Into<Option<&image::Handle>>) -> Avatar

/// `avatar::Sm` (24px), `avatar::Default` (32px), `avatar::Lg` (40px) or an
/// `f32` diameter. Without it, the avatar is 32px.
.size(size: impl Into<avatar::Size>)

/// Styles the surface, the fallback color and the inset border. Without it,
/// the surface is muted with a 1px border.
.style(style: impl Fn(&Theme) -> container::Style)

/// Diameter, fallback text size and badge size in pixels.
.geometry() -> avatar::Geometry
```

```rust
use icedcn::widget::{Avatar, avatar, image};

fn view(image: &image::Handle) -> Avatar<'static> {
    avatar(image).fallback("AT").size(avatar::Default)
}
```
