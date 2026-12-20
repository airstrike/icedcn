### Avatar

| API | Type | Default | Description |
| --- | --- | --- | --- |
| `avatar(image)` | `impl Into<Option<&image::Handle>>` | — | A handle shows the image; `None` shows the fallback. |
| `.size(size)` | `impl Into<avatar::Size>` | `avatar::Default` | `avatar::Sm` 24px, `avatar::Default` 32px, `avatar::Lg` 40px, or an `f32` diameter. |
| `.style(style)` | `impl Fn(&Theme) -> container::Style` | muted surface, 1px border | Styles the surface, the fallback color and the inset border. |

| API | Signature | Description |
| --- | --- | --- |
| `.geometry()` | `fn(&self) -> avatar::Geometry` | Diameter, fallback text size and badge size in pixels. |

```rust
use icedcn::widget::{Avatar, avatar, image};

fn view(image: &image::Handle) -> Avatar<'static> {
    avatar(image).fallback("AT").size(avatar::Default)
}
```
