## API Reference

### `resizable(first, second)`

```api
/// Creates two panels with a divider between them. Each panel occupies half
/// the space until the divider is moved.
resizable(first: impl Into<View>, second: impl Into<View>) -> Resizable

/// Sets the axis. With `Orientation::Horizontal` the panels are side by side.
/// With `Orientation::Vertical` they are stacked. The default is
/// `Orientation::Horizontal`.
.orientation(axis: Orientation)

/// Sets the share of the first panel in an uncontrolled split, from `0.0` to
/// `1.0`. The default is `0.5`.
.default_value(value: f32)

/// Sets the share of the first panel in a controlled split, from `0.0` to
/// `1.0`.
.value(value: f32)

/// Sets the message published with the new share when the divider is dragged
/// or moved with the keyboard.
.on_value_change(on_change: impl Fn(f32) -> Message)

/// Draws a grip on the divider.
.with_handle()

/// Sets the width. The default is `Fill`.
.width(width: impl Into<Length>)

/// Sets the height. The default is `Fill`.
.height(height: impl Into<Length>)
```

Tab moves focus to the divider. The arrow keys move it by one percent or by ten percent with Shift held. Home and End move it to the limits.
