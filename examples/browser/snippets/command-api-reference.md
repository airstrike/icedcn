## API Reference

### `command(items)`

```api
/// Creates an inline list of searchable actions in source order.
command(items: impl IntoIterator<Item = command::Item>) -> Command

/// Sets the placeholder of the search field. The default is
/// "Type a command or search...".
.placeholder(placeholder: impl Into<String>)

/// Sets the message drawn when nothing matches. The default is
/// "No results found.".
.empty(empty: impl Into<String>)

/// Sets the width. The default is `Fill`.
.width(width: impl Into<Length>)

/// Sets the most matches listed. The default is no limit.
.limit(limit: usize)

/// Replaces the search field. The closure receives an input containing the
/// query. Edits are published to the list.
.embedded(
    field: impl Fn(Input<command::Event>) -> impl Into<View<command::Event>>,
)
```

### `command::item(label)`

```api
/// Creates an action. The label is also its search text.
command::item(label: impl Into<String>) -> command::Item

/// Sets the heading of the group. Consecutive items with the same group are
/// listed under one heading.
.group(group: impl Into<String>)

/// Sets the icon drawn before the label, an iced `Text` glyph.
.icon(icon: impl Fn() -> iced::widget::Text)

/// Sets the keyboard hint drawn at the end of the row. No shortcut is
/// registered.
.shortcut(shortcut: &str)

/// Prevents selection. The item remains in the list.
.disabled(disabled: bool)

/// Sets the message published when the item is clicked or chosen with Enter.
.on_select(message: Message)
```

Items start enabled and have no group, icon, shortcut or message. Filtering is not case-sensitive. Every word of the query must appear in the label.

### `command::dialog(trigger, content)`

```api
/// Creates a modal command palette. It starts closed, has no close button and
/// is placed a third of the way down the window. The search field is focused
/// when it opens.
command::dialog(
    trigger: impl Fn(&dialog::Handle) -> impl Into<View>,
    content: impl Fn() -> Command,
) -> Dialog
```

The result is a regular `Dialog`. `.default_open(true)` opens an uncontrolled palette at first, and `.open(state).on_open_change(Message::OpenChanged)` controls it. Assign the new value in `update` on `OpenChanged`.

### Keyboard interaction

The arrow keys move through the enabled matches and stop at the ends. Home and End select the first and last enabled match. A selection made with the keyboard is scrolled into view, and moving the pointer over a row selects it. Enter publishes the message of the highlighted item. Escape or a click outside closes a dialog and returns focus to its trigger.
