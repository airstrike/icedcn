Wrap the content in `avatar::badge(..)` and pass `badge::presence` to `.style(..)` for a green status dot, or pass a style function to customize its surface and text color. Badge geometry follows `.size(...)` on its Avatar.

```rust
use icedcn::widget::avatar::badge;
use icedcn::widget::{Avatar, avatar, image};

fn view(hecrj: image::Handle) -> Avatar<'static> {
    avatar(hecrj)
        .fallback("HR")
        .badge(avatar::badge(avatar::dot()).style(badge::presence))
}
```
