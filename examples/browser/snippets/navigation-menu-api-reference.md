## API Reference

### `navigation_menu(entries)`

```api
/// Creates a horizontal menu of links and groups. A group opens on pointer
/// hover or on keyboard activation. A press outside closes it.
navigation_menu(
    entries: impl IntoIterator<Item = menubar::Entry>,
) -> Menubar

/// Sets the width of the bar. The default is `Shrink`.
.width(width: impl Into<Length>)

/// Sets the text size and line height of the triggers. The default is
/// `text::size::SM`.
.text_size(size: impl Into<Size>)

/// Sets the open group of a controlled menu by its zero-based index. `None`
/// closes every group.
.value(value: Option<usize>)

/// Sets the message published with the index of the group to open. `None` is
/// published when the open group closes.
.on_value_change(on_change: impl Fn(Option<usize>) -> Message)
```

### Entries

```api
/// Creates a group with a trigger label. The panel is built from `content`
/// each time it opens.
navigation_menu::menu(
    label: impl Into<Cow<str>>,
    content: impl Fn() -> impl Into<View>,
) -> menubar::Entry

/// Sets the width of the panel. The default is 176px.
.width(width: impl Into<Pixels>)

/// Creates a top-level link. Activating it publishes `message`.
navigation_menu::link(
    label: impl Into<Cow<str>>,
    message: Message,
) -> menubar::Entry
```

[Read the navigation_menu implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/navigation_menu.rs).
