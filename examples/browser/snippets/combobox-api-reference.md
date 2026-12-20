## API Reference

### `combobox(items)`

```api
/// Creates a searchable input from string labels. Each label is also the
/// value.
combobox(items: impl IntoIterator<Item = impl Into<Cow<str>>>) -> Combobox

/// Creates a combobox from items with separate values and labels.
combobox::options(items: impl IntoIterator<Item = combobox::Item>) -> Combobox

/// Sets the placeholder of the input, or of the search field in the popup.
.placeholder(placeholder: impl Into<String>)

/// Sets the message drawn when no item matches. The default is
/// "No items found.".
.empty(empty: impl Into<String>)

/// Sets the value of an uncontrolled combobox when it is mounted.
.default_value(value: impl Into<String>)

/// Sets the value of a controlled combobox. Choosing an item publishes the
/// message from `.on_value_change(..)` without changing the value.
.value(value: impl Into<String>)

/// Sets the message published with the chosen value. Clearing publishes an
/// empty string.
.on_value_change(on_change: impl Fn(String) -> Message)

/// Draws the selected items as removable chips and keeps the list open after a
/// selection. The default is `false`.
.multiple(enabled: bool)

/// Sets the values of an uncontrolled multiple combobox when it is mounted.
/// Also enables `.multiple(true)`.
.default_values(values: impl IntoIterator<Item = impl Into<String>>)

/// Sets the values of a controlled multiple combobox. Also enables
/// `.multiple(true)`.
.values(values: impl IntoIterator<Item = impl Into<String>>)

/// Sets the message published with every selected value after an item is
/// added or removed.
.on_values_change(on_change: impl Fn(Vec<String>) -> Message)

/// Highlights the first matching item when the list opens or is filtered. The
/// default is `false`.
.auto_highlight(enabled: bool)

/// Adds a clear button while a single value is selected. The default is
/// `false`.
.clearable(enabled: bool)

/// Draws the invalid border and ring. The default is `false`.
.invalid(enabled: bool)

/// Disables the input, the trigger, the chips and the items. A disabled
/// ancestor disables it too.
.disabled(disabled: bool)

/// Sets the size of all built-in text: items, the search field, chips, group
/// headings and the empty message. The default is 14px, and 12px for
/// descriptions.
.text_size(size: f32)

/// Sets the size of the editable text only. The default is the size of the
/// item labels.
.input_text_size(size: f32)

/// Sets the line height of built-in item text, descriptions and the empty
/// message.
.option_line_height(line_height: impl Into<LineHeight>)

/// Sets the width of the field. The default is 20 characters for an inline
/// input and 256px for a popup trigger.
.width(width: impl Into<Length>)

/// Replaces the chevron at the end of the input. The closure returns content
/// that converts into `View`.
.icon(icon: impl Fn() -> impl Into<View>)

/// Adds an icon at the start of the input. `combobox::globe` is provided.
.leading_icon(icon: impl Fn() -> impl Into<View>)

/// Sets the content of each item. The default is the label and the
/// description.
.format_item(format: impl Fn(&combobox::Item) -> impl Into<View>)

/// Moves the search field into a popup opened by a button. The default is
/// `false`.
.popup(enabled: bool)

/// Replaces the popup trigger. The closure receives the selected label. Also
/// enables `.popup(true)`. The default is an outline button.
.trigger(trigger: impl Fn(&str) -> impl Into<View>)

/// Sets the popup width. The default is the width of the anchor. For a popup
/// button of fixed width, allow 28px more for the inset search field.
.content_width(width: impl Into<Pixels>)

/// Shifts the popup horizontally. The default is 0.
.align_offset(offset: impl Into<Pixels>)

/// Draws separators between groups. The default is `true`.
.separators(enabled: bool)

/// Returns a Lucide globe icon for `.leading_icon(..)`.
combobox::globe() -> View
```

### `combobox::item(value, label)`

```api
/// Creates an item with a value and a label.
combobox::item(
    value: impl Into<Cow<str>>,
    label: impl Into<Cow<str>>,
) -> combobox::Item

/// Adds secondary text below the label.
.description(description: impl Into<Cow<str>>)

/// Sets the heading of the item's group.
.group(label: impl Into<Cow<str>>)
```

The query, the open state and an uncontrolled selection are kept in the widget tree. Defaults are applied once. Inherited settings are passed on to custom content, and its messages are still published.

### Keyboard interaction

Filtering ignores case and accents in the label. Up and Down move through the matching items, and Enter selects one. Home and End move to the first and last result while the list is open. Escape closes the list and restores focus. A click outside or Tab closes it without moving focus. In an empty multiple input Backspace removes the last chip. Left and Right move between chips, and Delete removes the focused chip. The focused result is scrolled into view.

[Read the combobox implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/combobox.rs).
