## API Reference

### `dropdown_menu(trigger, content)`

```api
/// Creates a closed, uncontrolled menu in a popover. Both closures receive a
/// `dropdown_menu::Handle`. The trigger and menu are built from `trigger` and
/// `content`.
dropdown_menu(
    trigger: impl Fn(&Handle) -> impl Into<View>,
    content: impl Fn(&Handle) -> impl Into<View>,
) -> DropdownMenu

/// Sets whether an uncontrolled menu starts open. The default is `false`.
.default_open(open: bool)

/// Sets the open state of a controlled menu.
.open(open: bool)

/// Sets the message published with the new open state.
.on_open_change(on_change: impl Fn(bool) -> Message)

/// Sets the preferred side of the trigger. The default is `Side::Bottom`.
.side(side: dropdown_menu::Side)

/// Sets the alignment with the trigger: `Align::Start`, `Align::Center` or
/// `Align::End`. The default is `Align::Start`.
.align(align: dropdown_menu::Align)

/// Sets the gap between the trigger and the menu. The default is 4px.
.side_offset(offset: impl Into<Pixels>)

/// Sets a fixed width for the menu. By default the menu is as wide as the
/// trigger and at least 128px wide.
.width(width: impl Into<Pixels>)
```

The menu has 4px of padding. It is modal: pointer input to the page is blocked while it is open, and a press outside closes it.

### `dropdown_menu::Handle`

```api
/// Wraps a child that opens or closes the menu when pressed. The child's own
/// messages are still published.
.trigger(child: impl Into<View>) -> popover::Trigger

/// Wraps a child that closes the menu when pressed.
.close(child: impl Into<View>) -> popover::Trigger

/// Returns `true` while the menu is open.
.is_open() -> bool
```

### `menu::item(content)`

```api
/// Creates an item. Selecting it publishes its message and closes the menu.
menu::item(content: impl Into<View>) -> menu::Item

/// Sets the message published when the item is selected.
.on_select(message: Message)

/// Sets the message published when the pointer or the keyboard highlights the
/// item. Highlighting is separate from selection.
.on_focus(message: Message)

/// Adds a keyboard hint at the end of the item.
.shortcut(shortcut: &str)

/// Disables the item. It is dimmed and cannot be selected.
.disabled(disabled: bool)

/// Indents the item to line up with items that have an icon.
.inset(inset: bool)

/// Sets the style: `menu::Destructive` or a `menu::Variant`. The default is
/// `menu::Variant::Default`.
.style(variant: impl Into<menu::Variant>)

/// Sets the label text size. Shortcuts and indicators keep their own sizes.
.text_size(size: impl Into<Size>)

/// Draws the item as the active option of a list controlled by the keyboard.
.highlighted(highlighted: bool)

/// Marks the item as a link with a pointer cursor. The destination is the
/// message set with `.on_select(..)`.
.anchor()

/// Creates an item with a trailing check while `checked` is `true`. Selecting
/// it publishes `on_checked_change` with the opposite value.
menu::item::checkbox(
    content: impl Into<View>,
    checked: bool,
    on_checked_change: impl Fn(bool) -> Message,
) -> menu::Item

/// Creates an item for `value` with a trailing check while `selected` is
/// `Some(value)`. Selecting it publishes `on_select(value)`. `V` is
/// `Eq + Copy`.
menu::item::radio(
    content: impl Into<View>,
    value: V,
    selected: Option<V>,
    on_select: impl Fn(V) -> Message,
) -> menu::Item
```

### Menu parts

```api
/// Creates a muted heading.
menu::label(label: impl IntoFragment) -> View

/// Creates a 1px rule with 4px of space above and below.
menu::separator() -> View

/// Stacks the children in a column.
menu::group(children: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Stacks children of different types in a column.
menu::group![child: impl Into<View>, ..] -> Column

/// Creates a submenu opened to the right of `content` while it is hovered.
/// Selecting an item inside closes the whole menu.
menu::sub(
    content: impl Into<View>,
    items: impl IntoIterator<Item = impl Into<View>>,
) -> menu::Sub

/// Creates a submenu from items of different types.
menu::sub![trigger: impl Into<View>, item: impl Into<View>, ..] -> menu::Sub

/// Creates a caption with a 16px icon before the label. Both are aligned like
/// a menu item.
menu::caption(icon: impl Into<View>, label: impl Into<View>) -> View
```

### Keyboard interaction

Enter, Space or Down Arrow on the focused trigger opens the menu at its first item. A menu opened with the pointer has no highlighted item until the pointer or the keyboard moves to one. Up and Down Arrow move between enabled items, and Home and End move to the first and last. Typing the start of a label moves focus to a match. Right Arrow opens the focused submenu, and Left Arrow returns to its parent.
