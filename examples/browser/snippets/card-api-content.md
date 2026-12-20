### Content

```api
/// Creates the body section. The horizontal padding is the card's spacing.
/// Outside a card the padding is 16px. There is no vertical padding.
card::content(child: impl Into<View>) -> card::Content

/// Sets the padding of the section.
.padding(padding: impl Into<Padding>)

/// Sets the width. The default is `Fill`.
.width(width: impl Into<Length>)

/// Sets the height. The default is `Shrink`.
.height(height: impl Into<Length>)
```

The card's gap does not apply to columns inside the section.
