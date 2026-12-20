### Badge

```api
/// Places the badge at the bottom right. A `Space`, a `Text` or a `View`
/// converts on its own.
.badge(badge: impl Into<avatar::Badge>)

/// Wraps the content so its surface can be styled.
avatar::badge(content: impl Into<View>) -> avatar::Badge

/// Styles the badge, keeping its 2px outer ring. Without it, the badge is
/// filled with the primary color.
.style(style: impl Fn(&Theme) -> container::Style)

/// Empty content for a presence dot.
avatar::dot() -> Space

/// Green status fill, darker in dark themes.
avatar::badge::presence(theme: &Theme) -> container::Style
```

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
            .badge(badge(avatar::dot()).style(badge::presence)),
        avatar(None)
            .fallback("IC")
            .badge(icon::plus().size(8).line_height(1.0)),
    ]
    .into()
}
```
