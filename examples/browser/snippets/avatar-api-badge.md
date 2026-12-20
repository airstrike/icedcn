### Badge

| API | Type | Default | Description |
| --- | --- | --- | --- |
| `.badge(badge)` | `impl Into<avatar::Badge>` | no badge | Places the badge at the bottom right. A `Space`, a `Text` or a `View` converts on its own. |
| `avatar::badge(content)` | `impl Into<View>` | — | Wraps the content so its surface can be styled. |
| `.style(style)` | `impl Fn(&Theme) -> container::Style` | primary | Styles the badge while keeping its 2px outer background ring. |

| API | Signature | Description |
| --- | --- | --- |
| `avatar::dot()` | `fn() -> Space` | Empty content for a presence dot. |
| `avatar::badge::presence` | `fn(&Theme) -> container::Style` | Green status fill, darker in dark themes. |

The badge disk is 8/10/12px for small/default/large. Small avatars hide the inner content. Compose-aware content inherits 8px; use `.size(8).line_height(1.0)` for a Lucide glyph.

```rust
use crate::icon;
use icedcn::View;
use icedcn::widget::avatar;
use icedcn::widget::avatar::badge;

fn view() -> View<'static> {
    avatar::group![
        avatar(None)
            .fallback("HR")
            .badge(avatar::badge(avatar::dot()).style(badge::presence)),
        avatar(None)
            .fallback("IC")
            .badge(icon::plus().size(8).line_height(1.0)),
    ]
    .into()
}
```
