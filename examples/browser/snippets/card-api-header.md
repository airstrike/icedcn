### Header

```api
/// Creates the header. A string is drawn in the title style. A `Text` or a
/// `View` is drawn with its own style.
card::header(title: impl card::IntoTitle) -> card::Header

/// Sets the description below the title. A string is drawn in the description
/// style. A `Text` or a `View` is drawn with its own style.
.description(description: impl card::IntoDescription)

/// Sets the action at the top right of the header. The action can be a button
/// or a badge.
.action(action: impl Into<View>)

/// Sets the horizontal inset. The default is the card's spacing. Outside a
/// card the default is 16px.
.inset(pixels: f32)
```

The title and the description are placed 4px apart.
