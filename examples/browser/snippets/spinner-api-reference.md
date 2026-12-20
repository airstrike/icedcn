## API Reference

### `spinner()`

```api
/// Creates a 16px loading indicator that turns continuously. An arc of 315
/// degrees is drawn.
spinner() -> Spinner

/// Sets the width and height in pixels. The default is 16px.
.size(size: f32)

/// Draws Lucide's loader-circle: an arc of 288 degrees with a radius of 9/24
/// of the size.
.circle()

/// Draws the eight radial strokes of Lucide's loader.
.spokes()

/// Sets the stroke width. The default is 2px, or 1/12 of the size for
/// `.circle()`.
.bar_height(height: f32)

/// Sets the time of one full turn. The default is 1s.
.rotation_duration(duration: Duration)

/// Sets the colors of the arc and the track. By default the arc is drawn in
/// the current text color and the track is transparent.
.style(style: impl Into<spinner::StyleFn>)

/// Returns the default style.
spinner::default(theme: &Theme) -> spinner::Style
```

The shape is set by the last call to `.circle()` or `.spokes()`.
