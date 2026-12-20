## API Reference

### `native_select(items)`

```api
/// Creates an uncontrolled select over `items`. The chosen item is shown. The
/// first item is shown until another is chosen.
native_select(
    items: impl IntoIterator<Item = native_select::Item>,
) -> NativeSelect

/// Sets the initial value of an uncontrolled select. The default is the value
/// of the first item.
.default_value(value: impl Into<String>)

/// Sets the value of a controlled select. Choosing another item publishes the
/// message from `.on_value_change(..)` without changing the value.
.value(value: impl Into<String>)

/// Sets the message published with the newly chosen value.
.on_value_change(on_change: impl Fn(String) -> Message)

/// Disables the select. A disabled ancestor also disables it.
.disabled(disabled: bool)

/// Sets the size: `Size::Sm` (28px) or `Size::Default` (32px). The default is
/// `Size::Default`.
.size(size: impl Into<Size>)

/// Sets the width. By default the width is set by the longest item.
.width(width: impl Into<Length>)

/// Sets the style: `native_select::Invalid` for an invalid value, or any pick
/// list style. The default is `native_select::Default`.
.style(style: impl Into<pick_list::StyleFn>)
```

### `native_select::item(value, label)`

```api
/// Creates an item with a value and a label.
native_select::item(
    value: impl Into<Cow<str>>,
    label: impl Into<Cow<str>>,
) -> native_select::Item

/// Creates a group of items under a non-selectable heading.
native_select::group(
    label: impl Into<Cow<str>>,
    options: impl IntoIterator<Item = native_select::Item>,
) -> native_select::Item
```

A list without groups is drawn by iced’s pick list. A list with groups is drawn by the same anchored list as Select.
