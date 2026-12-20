## API Reference

### `toggle_group(items)`

```api
/// Creates an uncontrolled group in single mode. The items are built by the
/// closure on every view. At spacing `0` the items are joined into one
/// segmented control.
toggle_group(
    items: impl Fn() -> impl IntoIterator<Item = toggle_group::Item>,
) -> ToggleGroup

/// Sets how many items can be pressed. With `Mode::Single` at most one item
/// can be pressed and a second press releases it. With `Mode::Multiple` any
/// number can be pressed. The default is `Mode::Single`.
.mode(mode: toggle_group::Mode)

/// Sets the initial pressed values of an uncontrolled group. By default no
/// item is pressed.
.default_value(values: impl IntoIterator<Item = impl Into<String>>)

/// Sets the pressed values of a controlled group. A press publishes the
/// message from `.on_value_change(..)` without changing the values.
.value(values: impl IntoIterator<Item = impl Into<String>>)

/// Sets the message published with the complete new set of pressed values.
.on_value_change(on_change: impl Fn(Vec<String>) -> Message)

/// Disables every item. A disabled ancestor also disables them.
.disabled(disabled: bool)

/// Sets the style of every item: `toggle_group::Default`,
/// `toggle_group::Outline` or a tweaked `Spec`. The default is
/// `toggle_group::Default`.
.style(style: impl Into<theme::toggle::Spec>)

/// Sets the size of every item. The default is `Size::Default`.
.size(size: impl Into<Size>)

/// Sets the direction. With `Orientation::Horizontal` the items are in a row.
/// With `Orientation::Vertical` they are in a column. The default is
/// `Orientation::Horizontal`.
.orientation(orientation: impl Into<Orientation>)

/// Sets the gap between items. The default is 0px.
.spacing(spacing: impl Into<Pixels>)

/// Sets the width of the group. The default is `Shrink`.
.width(width: impl Into<Length>)
```

### `toggle_group::item(value, content)`

```api
/// Creates an item for `value`.
toggle_group::item(
    value: impl Into<String>,
    content: impl Into<View>,
) -> toggle_group::Item

/// Disables the item.
.disabled(disabled: bool)

/// Sets the style of the item in place of the group's style.
.style(style: impl Into<theme::toggle::Spec>)

/// Makes the item a square with sides of `side`.
.square(side: impl Into<Pixels>)
```
