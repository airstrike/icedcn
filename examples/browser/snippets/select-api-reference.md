## API Reference

### `select(entries)`

```api
/// Creates an uncontrolled select over `entries`. The chosen item's label is
/// shown in the trigger. The placeholder is shown while nothing is chosen. A
/// press on the trigger opens a modal list aligned with the selected item.
/// The list scrolls when it is taller than the window.
select(entries: impl IntoIterator<Item = select::Entry>) -> Select

/// Sets the initial value of an uncontrolled select. By default nothing is
/// chosen.
.default_value(value: impl Into<String>)

/// Sets the value of a controlled select. Choosing an item publishes the
/// message from `.on_value_change(..)` without changing the value.
.value(value: impl Into<String>)

/// Sets the message published with the chosen value.
.on_value_change(on_change: impl Fn(String) -> Message)

/// Sets the text shown while nothing is chosen. The default is empty.
.placeholder(placeholder: impl Into<String>)

/// Disables the select. The trigger is dimmed and the list does not open. A
/// disabled ancestor also disables it.
.disabled(disabled: bool)

/// Sets the placement of the list. With `Position::ItemAligned` the selected
/// item is aligned with the trigger. With `Position::Popper` the list is placed
/// beside the trigger. The default is `Position::ItemAligned`.
.position(position: select::Position)

/// Sets the preferred side of a `Position::Popper` list. The default is
/// `Side::Bottom`.
.side(side: select::Side)

/// Sets the alignment of a `Position::Popper` list with the trigger. The
/// default is `Align::Center`.
.align(align: select::Align)

/// Sets the minimum width of the list. The list is kept inside the window. The
/// default is 144px.
.min_width(width: f32)

/// Sets the width of the trigger. The default is `Shrink`.
.width(width: impl Into<Length>)

/// Sets the size of the trigger: `Size::Sm` (28px) or `Size::Default`
/// (32px). The default is `Size::Default`.
.size(size: impl Into<Size>)

/// Sets the height of the trigger in pixels. It takes priority over the size.
.height(height: f32)

/// Sets the padding of the trigger.
.padding(padding: impl Into<Padding>)

/// Sets the text size of the trigger, the placeholder, the item labels and
/// the group headings. Content from `.format_item(..)` retains the size set
/// on it.
.text_size(size: f32)

/// Sets the line height of the trigger label and the placeholder. The default
/// is 20px at 14px.
.line_height(line_height: impl Into<LineHeight>)

/// Sets the line height of the item labels in the list.
.option_line_height(line_height: impl Into<LineHeight>)

/// Sets the font of the chosen label in the trigger.
.font(font: impl Into<Font>)

/// Sets the style. With `select::Invalid` a destructive border and a 3px
/// ring are drawn. The default is `select::Variant::Default`.
.style(variant: impl Into<select::Variant>)

/// Sets the trigger label for a chosen item. The closure receives the value
/// and the label.
.format_value(format: impl Fn(&str, &str) -> String)

/// Sets the content of each item in the list. The closure receives the value
/// and the label. Selection is unchanged.
.format_item(content: impl Fn(&str, &str) -> impl Into<View>)

/// Replaces the chevron with a 16px icon from an icon font.
.icon(icon: impl Fn() -> Text)

/// Replaces the chevron with other content, such as an SVG.
.icon_content(icon: impl Fn() -> impl Into<View>)

/// Sets the style of the trigger. The closure receives the button status,
/// whether the list is open and whether an item is chosen.
.trigger_style(
    style: impl Fn(&Theme, button::Status, bool, bool) -> button::Style,
)
```

With the trigger focused, type the start of a label to select the item. Enter, Space or an arrow key opens the list. In the list the arrow keys, Home, End and a label prefix move focus between items. Enter selects the focused item and Escape closes the list.

### Entries

```api
/// Creates an item with a value and a label.
select::item(
    value: impl Into<Cow<str>>,
    label: impl Into<Cow<str>>,
) -> select::Entry

/// Disables an item. It is dimmed and cannot be chosen.
.disabled(disabled: bool)

/// Creates a muted heading.
select::label(label: impl Into<Cow<str>>) -> select::Entry

/// Creates a 1px rule between items.
select::separator() -> select::Entry

/// Groups entries together.
select::group(entries: impl IntoIterator<Item = select::Entry>) -> select::Entry
```
