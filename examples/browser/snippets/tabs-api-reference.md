## API Reference

### `tabs(body)`

```api
/// Creates uncontrolled tabs. The closure receives a `tabs::Handle` and builds
/// the list, the triggers and the panels in the app's message type. Only the
/// active panel is mounted.
tabs(body: impl Fn(&Handle) -> impl Into<View>) -> Tabs

/// Sets the initial value of uncontrolled tabs. The default is `""`.
.default_value(value: impl Into<String>)

/// Sets the selected value of controlled tabs. A trigger publishes the message
/// from `.on_value_change(..)` without changing the value.
.value(value: impl Into<String>)

/// Sets the message published with the value of the tab a trigger selects.
.on_value_change(on_change: impl Fn(String) -> Message)

/// Sets the direction of the list and of the arrow keys:
/// `Orientation::Horizontal` or `Orientation::Vertical`. The default is
/// `Orientation::Horizontal`.
.orientation(orientation: tabs::Orientation)

/// Draws a line under the active tab in place of a filled pill. The default
/// is `false`.
.line(line: bool)

/// Sets the width of the list. Extra width is divided equally among horizontal
/// triggers. The default is `Shrink`.
.list_width(width: impl Into<Length>)

/// Rounds the list and its triggers into pills.
.rounded()

/// Sets the width of the tabs. The default is `Shrink`.
.width(width: impl Into<Length>)
```

### `tabs::Handle`

```api
/// Creates the list: a muted pill around the triggers.
.list(triggers: impl IntoIterator<Item = impl Into<View>>) -> View

/// Creates a trigger for `value`.
.trigger(value: impl Into<String>, label: impl Into<View>) -> tabs::Trigger

/// Creates a panel that is shown only while `value` is selected.
.content(value: &str, child: impl Into<View>) -> View

/// Returns the selected value.
.value() -> &str
```

### `tabs::Trigger`

```api
/// Excludes the trigger from pointer and keyboard selection.
.disabled(disabled: bool)

/// Draws an inset border of `width` on keyboard focus in place of the outer
/// ring.
.focus_border(width: impl Into<Pixels>, color: fn(&Theme) -> Color)
```

Left and Right move between tabs in a horizontal list. Up and Down move between tabs in a vertical list. Home and End select the first and last enabled tabs. Arrow navigation wraps at the ends. Tab moves focus out of the list. When a horizontal list of intrinsic width is wider than its viewport, keyboard navigation scrolls the focused trigger into view.
