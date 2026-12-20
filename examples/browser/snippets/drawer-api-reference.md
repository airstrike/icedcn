## API Reference

### `drawer(trigger, content)`

```api
/// Creates a closed, uncontrolled drawer at the bottom edge of the window. Both
/// closures receive a `dialog::Handle`. The result is a `Dialog` with no close
/// button.
drawer(
    trigger: impl Fn(&Handle) -> impl Into<View>,
    content: impl Fn(&Handle) -> impl Into<View>,
) -> Dialog

/// Sets the window edge: `drawer::Side::Top`, `Right`, `Bottom` or `Left`.
.side(side: drawer::Side)

/// Sets the largest height of a top or bottom drawer as a fraction of the
/// window height, from 0.1 to 1. The default is 0.8.
.height_fraction(fraction: f32)

/// Draws a centered dialog of at most `max_width` on windows 768px wide and
/// wider. Both forms share one open state.
.desktop_dialog(max_width: f32)

/// Sets whether an uncontrolled drawer starts open. The default is `false`.
.default_open(open: bool)

/// Sets the open state of a controlled drawer.
.open(open: bool)

/// Sets the message published with the new open state.
.on_open_change(on_change: impl Fn(bool) -> Message)

/// Creates a header with a title over a muted description.
drawer::header(title: &str, description: &str) -> View

/// Creates a footer with its actions stacked in a column with 16px of padding.
drawer::footer(actions: impl IntoIterator<Item = impl Into<View>>) -> Column
```

The other `Dialog` builders apply as well.

[Read the drawer implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/drawer.rs).
