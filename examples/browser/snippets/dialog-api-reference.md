## API Reference

### `dialog(trigger, content)`

```api
/// Creates a closed, uncontrolled dialog. Both closures receive a
/// `dialog::Handle` and return content in the app's message type. The trigger
/// and panel are built from `trigger` and `content`. The panel is built anew
/// each time the dialog opens.
dialog(
    trigger: impl Fn(&Handle) -> impl Into<View>,
    content: impl Fn(&Handle) -> impl Into<View>,
) -> Dialog

/// Sets whether an uncontrolled dialog starts open. The default is `false`.
.default_open(open: bool)

/// Sets the open state of a controlled dialog. Triggers and close buttons
/// publish the message from `.on_open_change(..)` without changing the state.
.open(open: bool)

/// Sets the message published with the new open state when the dialog is
/// opened or dismissed.
.on_open_change(on_change: impl Fn(bool) -> Message)

/// Draws the close button in the corner of the panel. The default is `true`.
.show_close_button(show: bool)

/// Sets the maximum width of the panel. The default is 384px.
.max_width(max_width: f32)

/// Adds a scrollable body between the header and the footer. Its height is at
/// most half the window height.
.scrollable_body(body: impl Fn(&Handle) -> impl Into<View>)

/// Adds a footer of actions that stays in view while the body scrolls. Below
/// 640px the actions fill the panel and are stacked in reverse order.
.footer(actions: impl Fn(&Handle) -> impl IntoIterator<Item = impl Into<View>>)

/// Sets the horizontal alignment of the footer actions on wide windows. The
/// default is `Horizontal::Right`.
.footer_align_x(alignment: Horizontal)

/// Places the top edge of the panel at a fraction of the window height. The
/// panel is kept inside the margins. By default the panel is centered.
.top(fraction: f32)

/// Sets the padding of the panel. The default is 16px.
.padding(padding: u16)

/// Sets the smallest distance between the panel and the window edge. The
/// default is 16px.
.margin(margin: f32)

/// Dims the window behind the dialog. Input outside the panel is blocked
/// either way. The default is `true`.
.backdrop(visible: bool)

/// Sets the style of the panel.
.style(style: fn(&Theme) -> dialog::Style)

/// Creates a header with a title over a muted description.
dialog::header(title: &str, description: &str) -> View

/// Creates a footer with its actions in a row aligned to the end.
dialog::footer(actions: impl IntoIterator<Item = impl Into<View>>) -> Container
```

### `dialog::Handle`

```api
/// Wraps a child that opens the dialog when pressed. The child's own messages
/// are still published.
.trigger(child: impl Into<View>) -> dialog::Trigger

/// Wraps a child that closes the dialog when pressed. The child's own messages
/// are still published.
.close(child: impl Into<View>) -> dialog::Trigger

/// Returns `true` while the dialog is open.
.is_open() -> bool
```

A press outside the panel or Escape dismisses the dialog. Tab and Shift+Tab cycle through the controls in the panel. Focus returns to the trigger when the dialog is dismissed.
