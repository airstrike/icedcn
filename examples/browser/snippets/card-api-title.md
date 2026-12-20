### Title

```api
/// Creates a title in a 16px medium font with a 1.375 line height and the
/// foreground color. In a small card the size is 14px.
card::title(content: impl IntoFragment) -> Text
```

A size set on the text with `.size(..)` takes priority over the card's size.
