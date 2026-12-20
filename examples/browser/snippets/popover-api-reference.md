## API Reference

### `popover(trigger, content)`

```api
/// Creates a closed, uncontrolled popover. Both closures receive a
/// `popover::Handle` and return content in the app's message type. The trigger
/// is built from `trigger`. The panel is built from `content` each time the
/// popover opens.
popover(
    trigger: impl Fn(&Handle) -> impl Into<View>,
    content: impl Fn(&Handle) -> impl Into<View>,
) -> Popover

/// Sets whether an uncontrolled popover starts open. The default is `false`.
.default_open(open: bool)

/// Sets the open state of a controlled popover. Triggers and dismissals
/// publish the message from `.on_open_change(..)` without changing the state.
.open(open: bool)

/// Sets the message published with the new open state when the popover is
/// opened or dismissed.
.on_open_change(on_change: impl Fn(bool) -> Message)

/// Sets the preferred side of the trigger. The panel is placed on the
/// opposite side when there is no room. The default is `Side::Bottom`.
.side(side: popover::Side)

/// Sets the alignment with the trigger: `Align::Start`, `Align::Center` or
/// `Align::End`. The default is `Align::Center`.
.align(align: popover::Align)

/// Sets the gap between the trigger and the panel. The default is 4px.
.side_offset(offset: impl Into<Pixels>)

/// Sets the inward offset of a start- or end-aligned panel along the trigger.
/// The default is 0px.
.align_offset(offset: impl Into<Pixels>)

/// Sets the width of the panel. The default is 288px.
.width(width: impl Into<Pixels>)

/// Creates a header with a title over a muted description.
popover::header(title: &str, description: &str) -> View
```

### `popover::Handle`

```api
/// Wraps a child that opens or closes the popover when pressed. The child's
/// own messages are still published.
.trigger(child: impl Into<View>) -> popover::Trigger

/// Wraps a child that closes the popover when pressed. The child's own
/// messages are still published.
.close(child: impl Into<View>) -> popover::Trigger

/// Returns `true` while the popover is open.
.is_open() -> bool
```

The first control in the panel is focused when the panel opens. Text in a focused input is selected. Tab and Shift+Tab move between controls. Escape or a press outside dismisses the panel. A press outside also reaches the page below.
