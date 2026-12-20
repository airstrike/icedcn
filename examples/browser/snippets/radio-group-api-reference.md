## API Reference

### `radio_group(body)`

```api
/// Creates an uncontrolled group with no item checked. The closure receives a
/// `radio::group::Handle` and lays out the items.
radio_group(body: impl Fn(&Handle) -> impl Into<View>) -> radio::Group

/// Sets the initial value of an uncontrolled group. The default is `""`.
.default_value(value: impl Into<String>)

/// Sets the checked value of a controlled group. Choosing another item
/// publishes the message from `.on_value_change(..)` without changing the
/// value.
.value(value: impl Into<String>)

/// Sets the message published with the value of the newly checked item.
.on_value_change(on_change: impl Fn(String) -> Message)

/// Disables every item. A disabled ancestor also disables them.
.disabled(disabled: bool)
```

A `field` around an item links the label to the item. A press on the label checks the item.

### `radio::group::Handle`

```api
/// Creates a 16px circle for `value`. It is filled with the primary color
/// while checked.
.item(value: impl Into<String>) -> radio::group::Item

/// Returns the checked value.
.value() -> &str
```

### `radio::group::Item`

```api
/// Draws the destructive border and the validation ring.
.invalid(invalid: bool)

/// Disables the item.
.disabled(disabled: bool)

/// Sets the style of the circle and its indicator. `Status` and `Style` are
/// the types of iced's `radio` module. A disabled item is still drawn at half
/// opacity.
.style(style: impl Fn(&Theme, Status) -> Style)
```

Tab moves focus to the checked item or to the first enabled item when none is checked. The next Tab moves focus out of the group. The arrow keys check the previous or next enabled item and wrap at the ends. Home and End check the first and last enabled items.

### `radio(label, value, selected, on_click)`

```api
/// Creates a controlled radio for `value`. It is checked while `selected` is
/// `Some(value)`. Choosing it publishes `on_click(value)`. `V` is `Eq + Copy`.
radio(
    label: impl Into<String>,
    value: V,
    selected: Option<V>,
    on_click: impl Fn(V) -> Message,
) -> Radio

/// Sets the gap between the circle and the label.
.spacing(spacing: impl Into<Pixels>)

/// Sets the diameter of the circle.
.size(size: impl Into<Pixels>)

/// Sets the text size of the label.
.text_size(size: impl Into<Pixels>)

/// Disables the radio. Its selection is still drawn at half opacity.
.disabled(disabled: bool)
```
