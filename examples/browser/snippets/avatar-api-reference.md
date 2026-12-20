### Avatar

```api
/// Creates an avatar. With a handle the image is drawn; with `None` the
/// fallback is drawn.
avatar(image: impl Into<Option<&image::Handle>>) -> Avatar

/// Sets the diameter: `avatar::Sm` (24px), `avatar::Default` (32px),
/// `avatar::Lg` (40px) or any `f32`. The default is 32px.
.size(size: impl Into<avatar::Size>)

/// Sets the style of the surface, the fallback color and the inset border.
/// The default is a muted surface with a 1px border.
.style(style: impl Fn(&Theme) -> container::Style)

/// Returns the diameter, the fallback text size and the badge size, in
/// pixels.
.geometry() -> avatar::Geometry
```

```rust
use icedcn::widget::{Avatar, avatar, image};

fn view(image: &image::Handle) -> Avatar<'static> {
    avatar(image).fallback("AT").size(avatar::Default)
}
```
