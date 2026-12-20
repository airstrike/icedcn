### Footer

```api
/// Creates the footer: a muted band below a top border. Its lower corners are
/// rounded. The padding on all sides is the card's spacing. Outside a card
/// the padding is 16px.
card::footer(child: impl Into<View>) -> card::Footer

/// Sets the padding on all sides.
.spacing(spacing: impl Into<Pixels>)

/// Creates a footer that places its children in a row 8px apart.
card::footer::row(
    children: impl IntoIterator<Item = impl Into<View>>,
) -> card::Footer
```

Pass a row or a column to `card::footer(..)` to arrange several controls.
