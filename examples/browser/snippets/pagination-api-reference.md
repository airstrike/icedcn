## API Reference

### `pagination(items)`

```api
/// Creates a centered row of items with a 2px gap.
pagination(items: impl IntoIterator<Item = impl Into<View>>) -> Pagination

/// Creates a pagination row from items of different types.
pagination![item: impl Into<View>, ..] -> Pagination

/// Sets the width of the row. The default is `Fill`.
.width(width: impl Into<Length>)
```

### `pagination::link(content)`

```api
/// Creates a page number drawn as a square ghost button.
pagination::link(content: impl Into<View>) -> pagination::Link

/// Marks the link as the current page. The current page is drawn with an
/// outline. The default is `false`.
.active(active: bool)

/// Sets the message published when the link is pressed.
.on_press(message: Message)
```

### `pagination::previous()` and `pagination::next()`

```api
/// Creates a ghost button labelled "Previous" after a chevron.
pagination::previous() -> pagination::Step

/// Creates a ghost button labelled "Next" before a chevron.
pagination::next() -> pagination::Step

/// Replaces the label.
.label(label: impl Into<View>)

/// Replaces the `‹` or `›` glyph with an icon.
.icon(icon: impl Into<View>)

/// Sets the message published when the button is pressed.
.on_press(message: Message)
```

### `pagination::ellipsis()`

```api
/// Creates a 32px marker for pages that are not shown.
pagination::ellipsis() -> pagination::Ellipsis

/// Replaces the `…` glyph with an icon.
.icon(icon: impl Into<View>)
```
