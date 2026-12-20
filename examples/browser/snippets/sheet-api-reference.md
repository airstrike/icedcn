## API Reference

### `sheet(trigger, content)`

```api
/// Creates a closed, uncontrolled sheet on the right edge. Both closures
/// receive a `dialog::Handle`. The trigger and panel are built from `trigger`
/// and `content`.
sheet(
    trigger: impl Fn(&Handle) -> impl Into<View>,
    content: impl Fn(&Handle) -> impl Into<View>,
) -> Sheet

/// Sets the window edge: `Side::Top`, `Side::Right`, `Side::Bottom` or
/// `Side::Left`. The default is `Side::Right`.
.side(side: sheet::Side)

/// Limits a top or bottom sheet to a fraction of the window height.
.max_height_ratio(fraction: f32)

/// Sets whether an uncontrolled sheet starts open. The default is `false`.
.default_open(open: bool)

/// Sets the open state of a controlled sheet. Triggers and close buttons
/// publish the message from `.on_open_change(..)` without changing the state.
.open(open: bool)

/// Sets the message published with the new open state when the sheet is
/// opened or dismissed.
.on_open_change(on_change: impl Fn(bool) -> Message)

/// Draws the close button in the corner of the panel. The default is `true`.
.show_close_button(show: bool)

/// Creates a header with a title over a muted description and 16px of
/// padding.
sheet::header(title: &str, description: &str) -> View

/// Creates a footer with its actions stacked at the bottom of the panel.
sheet::footer(actions: impl IntoIterator<Item = impl Into<View>>) -> Container

/// Lays out a header, a body at the remaining height and a footer of actions.
/// The body has 16px of horizontal padding.
sheet::content(
    header: impl Into<View>,
    body: impl Into<View>,
    actions: impl IntoIterator<Item = impl Into<View>>,
) -> View
```

The trigger, close action, focus handling and controlled state are the same as in [Dialog](icedcn://component/dialog).

Left and right sheets are as tall as the window and 75% as wide. On windows at least 640px wide their width is at most 384px. Top and bottom sheets are sized to their content.
