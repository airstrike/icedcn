## API Reference

### `accordion(items)`

```api
/// Creates an accordion with its items at zero-based positions. An item is an
/// `accordion::item(..)` or a `(trigger, body)` pair whose parts convert into
/// `View`.
accordion(
    items: impl IntoIterator<Item = impl Into<accordion::Slot>>,
) -> Accordion

/// Creates an accordion from items of different types. `accordion![]` creates
/// an empty accordion.
accordion![item: impl Into<accordion::Slot>, ..] -> Accordion

/// Creates an accordion whose selection and child state are associated with
/// each key. Keys must be unique.
accordion::keyed(
    items: impl IntoIterator<Item = (Key, impl Into<accordion::Slot>)>,
) -> Accordion

/// Appends an item at the next position.
.push(item: impl Into<accordion::Slot>)

/// Appends items in order.
.extend(items: impl IntoIterator<Item = impl Into<accordion::Slot>>)

/// Appends an item to a keyed accordion.
.push(key: Key, item: impl Into<accordion::Slot>)

/// Appends `(key, item)` pairs to a keyed accordion in order.
.extend(items: impl IntoIterator<Item = (Key, impl Into<accordion::Slot>)>)

/// Sets the style: `theme::accordion::Default`, `theme::accordion::Card` or a
/// tweaked `theme::accordion::Spec`. The default is
/// `theme::accordion::Default`.
.style(style: impl Into<theme::accordion::StyleFn>)

/// Sets the padding around the items. The default is zero.
.padding(padding: impl Into<Padding>)
```

`Key` is `usize` for positional items and the key type for keyed items. Removed items lose their child state. Controls are reset when a removed key is added again. On a keyed accordion the open selection, input contents, focus and animation are associated with each key.

### Single selection

At most one item is open. The accordion starts closed and its selection is uncontrolled.

```api
/// Sets the item that is open when an uncontrolled accordion is mounted.
.default_value(value: Key)

/// Sets the open item of a controlled accordion. `None` closes every item.
.value(value: Option<Key>)

/// Sets the message published with the new open item, or `None` when the open
/// item closes.
.on_value_change(on_change: impl Fn(Option<Key>) -> Message)

/// Sets whether pressing the open trigger closes it. The default is `true`.
.collapsible(collapsible: bool)

/// Allows several items to be open. The value and defaults are kept, and a
/// single-selection message is cleared.
.multiple() -> Accordion
```

### Multiple selection

`.multiple()` comes before these builders.

```api
/// Sets the items that are open when an uncontrolled accordion is mounted.
.default_value(value: impl IntoIterator<Item = Key>)

/// Sets the open items of a controlled accordion. Repeated keys are ignored.
.value(value: impl IntoIterator<Item = Key>)

/// Sets the message published with the complete new set of open items.
.on_value_change(on_change: impl Fn(Vec<Key>) -> Message)
```

The open items of a controlled accordion are always those of the app's value. Pressing a trigger publishes the change only. The default of an uncontrolled accordion is applied once, and later changes are kept across rebuilds. Keys that match no item are ignored.

### `accordion::item(trigger, body)`

```api
/// Creates an item from a trigger and a body.
accordion::item(
    trigger: impl Into<View>,
    body: impl Into<View>,
) -> accordion::Item

/// Disables the trigger. An open body remains enabled.
.disabled(disabled: bool)

/// Insets the trigger and the body horizontally by `pixels`. The divider
/// remains full width.
.inset(pixels: f32)

/// Replaces the indicator drawn while the item is closed.
.chevron_closed(icon: impl Into<View>)

/// Replaces the indicator drawn while the item is open.
.chevron_open(icon: impl Into<View>)

/// Replaces the body.
.content(body: impl Into<View>)
```

Inherited settings are passed on to the trigger and the body. Settings made on a child take precedence.
