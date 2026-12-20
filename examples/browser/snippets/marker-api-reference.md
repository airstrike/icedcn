## API Reference

### `marker(content)`

```api
/// Creates an inline status or activity note in muted 14px text.
marker(content: impl Into<View>) -> Marker

/// Adds a 16px icon before the label.
.icon(icon: impl Into<View>)

/// Sets the style. With `marker::Separator` a rule is drawn on each side of the
/// note. With `marker::Border` a rule is drawn below it. The default is
/// `marker::Style::Default`.
.style(style: marker::Style)

/// Centers the icon above the label. The default is `false`.
.stacked(stacked: bool)

/// Creates a 14px label with a highlight that moves across the text.
marker::shimmer(label: impl Into<String>) -> Shimmer
```
