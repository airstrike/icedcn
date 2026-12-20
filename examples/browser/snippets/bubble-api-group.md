### Group

```api
/// Creates a full-width column of bubbles from the same sender with 8px gaps.
bubble::group(items: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Creates a group from bubbles of different types.
bubble::group![item: impl Into<View>, ..] -> Column

/// Sets the gap between bubbles. The default is 8px.
.spacing(spacing: impl Into<Pixels>)
```

Set the alignment on each bubble. The other layout builders of the column also apply. Alignment set on an enclosing message is passed on to the bubbles.
