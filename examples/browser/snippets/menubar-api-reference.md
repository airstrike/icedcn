## API Reference

### `menubar(entries)`

```api
/// Creates a bar of menus. The arrow keys move between its entries.
menubar(entries: impl IntoIterator<Item = menubar::Entry>) -> Menubar

/// Sets the width of the bar. The default is `Shrink`.
.width(width: impl Into<Length>)

/// Sets the text size and line height of the menu triggers. The default is
/// `text::size::SM`.
.text_size(size: impl Into<Size>)

/// Sets the expanded menu of a controlled bar by its zero-based index. `None`
/// closes every menu.
.value(value: Option<usize>)

/// Sets the message published with the index of the menu to expand, or `None`
/// when the open menu closes.
.on_value_change(on_change: impl Fn(Option<usize>) -> Message)
```

### `menubar::menu(label, content)`

```api
/// Creates a menu with a trigger label. The panel is composed from the same
/// `menu::` parts as the Dropdown Menu.
menubar::menu(
    label: impl Into<Cow<str>>,
    content: impl Fn() -> impl Into<View>,
) -> menubar::Entry

/// Sets the width of the menu panel. The default is 176px.
.width(width: impl Into<Pixels>)
```

[Read the menubar implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/menubar.rs).
