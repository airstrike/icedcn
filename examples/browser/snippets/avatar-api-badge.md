### Badge

```api
/// Sets the badge at the bottom right of the avatar. A `Space`, a `Text` or a
/// `View` can be converted into a badge without a wrapper.
.badge(badge: impl Into<avatar::Badge>)

/// Wraps content in a badge so that its style can be set.
avatar::badge(content: impl Into<View>) -> avatar::Badge

/// Sets the badge style. The 2px outer ring is preserved. By default the badge
/// is filled with the primary color.
.style(style: impl Fn(&Theme) -> container::Style)

/// Returns an empty `Space` for a presence dot.
avatar::dot() -> Space

/// Returns a green status fill. The shade is darker in dark themes.
avatar::badge::presence(theme: &Theme) -> container::Style
```

The badge is 8, 10 or 12px across on small, default and large avatars. On small avatars the content is hidden and only the dot is drawn. Content that implements `Compose` is given an 8px size. Set `.size(8).line_height(1.0)` on a Lucide glyph.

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
