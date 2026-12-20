### Group

```api
/// Creates a horizontal strip of cards with 12px gaps and 4px of vertical
/// padding.
attachment::group(
    cards: impl IntoIterator<Item = impl Into<View>>,
) -> attachment::Group

/// Sets the color used for the edge fade. Set it when the canvas differs from
/// the theme background. The default is the theme background.
.fade_to(background: fn(&Theme) -> Color)
```

Card sizes are unchanged. Wheel and arrow key scrolling stop at the start of a card, with 4px of scroll padding. Use Home and End to scroll to the ends. An action that receives focus off screen is scrolled into view. The scrollbar is hidden. The fade extends over the smaller of 12% of the strip's width and 40px. The examples set `.fade_to(..)`.
