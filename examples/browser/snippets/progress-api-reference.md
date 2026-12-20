## API Reference

### `progress(value)`

```api
/// Creates a progress bar. The value is clamped to `0.0..=100.0`.
progress(value: f32) -> Progress

/// Sets the value. It is clamped to `0.0..=100.0`. A change of value is eased
/// over 150ms.
.value(value: impl Into<f32>)

/// Sets the width of the bar. The default is `Fill`.
.width(width: impl Into<Length>)

/// Sets the style: `theme::progress_bar::Default` or a tweaked
/// `theme::progress_bar::Spec`. The default is `theme::progress_bar::Default`.
.style(style: impl Into<progress_bar::StyleFn>)

/// Sets the message published with the value when the easing stops.
.on_idle(on_idle: impl Fn(f32) -> Message)
```

The bar is 4px tall.
