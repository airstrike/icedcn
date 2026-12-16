### AvatarBadge

| Rust API | Type | Default | Behavior |
| --- | --- | --- | --- |
| `avatar::badge(avatar, content)` | `Avatar`, `impl Into<View>` | no badge | Returns the Avatar with a retained badge, usable in a group. |
| `.badge_style(style)` | `Fn(&Theme) -> container::Style` | primary | Styles the badge while retaining its 2px outer background ring. |
| `avatar::badge::presence` | style function | green | Uses a green status fill that adapts to the theme. |
| `avatar::dot()` | empty `Space` | — | Presence-dot content. |

The badge disk is 8/10/12px for small/default/large. Small avatars hide the inner content. Compose-aware content inherits 8px; use `.size(8).line_height(1.0)` for a Lucide glyph.

```rust
use crate::icon;
use icedcn::View;
use icedcn::widget::avatar;
use icedcn::widget::avatar::badge;

fn view() -> View<'static> {
    avatar::group![
        avatar::badge(avatar(None).fallback("HR"), avatar::dot())
            .badge_style(badge::presence),
        avatar::badge(
            avatar(None).fallback("IC"),
            icon::plus().size(8).line_height(1.0),
        ),
    ]
    .into()
}
```
