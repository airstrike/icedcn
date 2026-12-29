## API Reference

### Slider

```api
/// Creates an uncontrolled slider over `range`. The value starts at the start
/// of the range. `T` is `Copy + From<u8> + PartialOrd`.
slider(range: RangeInclusive<T>) -> Slider

/// Creates a slider with two thumbs. They start at the bounds and cannot pass
/// each other.
slider::range(bounds: RangeInclusive<T>) -> Slider

/// Creates a slider with one thumb for each value in the array.
slider::multiple(bounds: RangeInclusive<T>, values: [T; N]) -> Slider

/// Sets the initial value of an uncontrolled slider. It is clamped to the
/// range. With several thumbs it is an array.
.default_value(value: T)

/// Sets the value of a controlled slider. Dragging publishes the message from
/// `.on_value_change(..)` without changing the value. With several thumbs it
/// is an array.
.value(value: T)

/// Sets the message published with the new value while a thumb is dragged.
/// With several thumbs the whole array is published.
.on_value_change(on_change: impl Fn(T) -> Message)

/// Sets the message published when a thumb is released.
.on_release(message: Message)

/// Sets the value restored by a Ctrl-click or a Cmd-click.
.default(default: impl Into<T>)

/// Sets the step between values. The default is 1.
.step(step: impl AsPrimitive<f64>)

/// Sets the step while Shift is held. By default Shift has no effect.
.shift_step(step: impl AsPrimitive<f64>)

/// Disables the slider. Its value is still drawn at half opacity. A disabled
/// ancestor also disables it.
.disabled(disabled: bool)

/// Sets the axis: `Orientation::Horizontal` or `Orientation::Vertical`.
/// Values increase from bottom to top on a vertical track. The default is
/// `Orientation::Horizontal`.
.orientation(orientation: impl Into<Orientation>)

/// Sets the width. The default is `Fill`, or 16px when vertical.
.width(width: impl Into<Length>)

/// Sets the height. The default is 16px, or 160px when vertical.
.height(height: impl Into<Length>)

/// Adds a tick at a fraction of the range, independent of step size.
.marker(marker: slider::Marker)
.marker_with(marker: impl Fn(&Theme) -> slider::Marker)

/// Paints an interval above the rail and below the ticks and thumbs.
.segment(segment: slider::Segment)
.segment_with(segment: impl Fn(&Theme) -> slider::Segment)

/// Sets the style of the track and the thumbs.
.style(style: impl Fn(&Theme, slider::Status) -> slider::Style)
```

The arrow keys move a focused thumb by one step. Page Up and Page Down move it by ten steps. Home and End move it to the nearest bound it may reach. A thumb stops when it reaches its neighbor.

A tick and a hatched interval can share a limit even between selectable steps. The thumb can move past it. Use `over_fill` to keep the stripes visible on the filled part of the rail.

```rust
use icedcn::widget::slider;

slider(0..=100)
    .step(5)
    .marker_with(|theme| slider::Marker::new(0.375, theme.neutral.foreground))
    .segment_with(|theme| {
        slider::Segment::hatched(0.375..=1.0, theme.muted.foreground)
            .over_fill(theme.primary.foreground)
    })
```
