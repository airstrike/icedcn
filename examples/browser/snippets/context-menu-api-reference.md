## API Reference

### `context_menu(trigger, content)`

```api
/// Creates a menu opened by a right press inside the trigger area. Both
/// closures receive a `popover::Handle`. The menu content is composed from the
/// same `menu::` parts as the Dropdown Menu.
context_menu(
    trigger: impl Fn(&popover::Handle) -> impl Into<View>,
    content: impl Fn(&popover::Handle) -> impl Into<View>,
) -> ContextMenu

/// Sets a fixed width for the menu. By default the menu is as wide as its items
/// and at least 144px wide.
.width(width: impl Into<Pixels>)

/// Sets the message published with the new open state.
.on_open_change(on_change: impl Fn(bool) -> Message)
```

The menu opens 2px to the right of the pointer with its top edge level with the pointer. It is flipped and shifted to stay inside the window. Selecting an item closes the menu. The menu is modal, and a press outside it or Escape closes it.

There is no long press on touch and no keyboard navigation. A right press while the menu is open closes it.
