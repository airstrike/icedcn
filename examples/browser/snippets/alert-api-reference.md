### Alert

```api
/// Creates an alert with the default style and no parts.
alert() -> Alert

/// Sets the 16px icon at the leading edge. The default is no icon.
.icon(icon: impl Into<View>)

/// Sets the style: `alert::Default`, `alert::Destructive` or a tweaked
/// `alert::Spec`. The default is `alert::Default`.
.style(style: impl Into<alert::Spec>)

/// Sets the maximum outer width. By default the width is not limited.
.max_width(max_width: impl Into<Pixels>)
```

`alert::Default` has a card background and a muted description. `alert::Destructive` has a destructive foreground and a description at 90% opacity. Both variants have a neutral border. The examples use a maximum width of 448px.
