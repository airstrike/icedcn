### Card

```api
/// Creates a card. The surface has a 1px border at 10% of the foreground
/// color and 14px corners.
card(content: impl Into<View>) -> Card

/// Sets the size: `Size::Default` or `Size::Sm`. Small cards use 12px spacing
/// and 14px titles. The default is `Size::Default`.
.size(size: impl Into<Size>)

/// Sets the gap between sections, the vertical padding and the horizontal
/// inset of each section. The default is 16px. At `Size::Sm` the default is
/// 12px.
.spacing(spacing: impl Into<Pixels>)

/// Sets only the gap between sections. The default is the spacing.
.gap(gap: impl Into<Pixels>)

/// Sets the width. The default is `Shrink`.
.width(width: impl Into<Length>)

/// Sets the height. The default is `Shrink`.
.height(height: impl Into<Length>)

/// Sets the padding. The default is the spacing above and below. The bottom
/// padding is 0 when the card has a footer.
.padding(padding: impl Into<Padding>)

/// Sets whether the content is clipped. The default is `true`.
.clip(clip: bool)

/// Sets the style of the card surface.
.style(style: impl Fn(&Theme) -> container::Style)
```

Use `.width(Fill.max(384))` to fill the available width up to 384px. Use `.padding(0)` for a card that begins with an image. Spacing set on a column and padding set on a section take priority over the card's values. A nested card has its own spacing.
