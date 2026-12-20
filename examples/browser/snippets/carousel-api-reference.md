## API Reference

[Read the carousel implementation](https://github.com/airstrike/icedcn/blob/HEAD/widget/src/carousel.rs).

### `carousel(count, slide)`

```api
/// Creates a carousel of `count` slides. `slide` receives the zero-based index
/// of each slide. All slides stay mounted.
carousel(
    count: usize,
    slide: impl Fn(usize) -> impl Into<View>,
) -> Carousel

/// Sets the track width. Allow another 48px on each side for horizontal
/// controls. The default is `Fill`.
.width(width: impl Into<Length>)

/// Sets the track height in pixels. Allow another 48px above and below for
/// vertical controls. The default is the height of the slides.
.height(pixels: f32)

/// Sets the number of slides in view, each of equal size. The default is 1 and
/// the minimum is 1.
.visible(count: usize)

/// Sets the gap between slides in pixels. The default is 16.
.spacing(gap: f32)

/// Sets the direction of the track and of dragging. The default is
/// `Orientation::Horizontal`.
.orientation(axis: Orientation)

/// Sets the alignment of the slides at each snap: start, center or end. The
/// default is `Alignment::Center`. Without looping the first and last slides
/// remain inside the track.
.align(align: Alignment)

/// Wraps navigation and dragging when there are more slides than are in view.
/// The default is `false`.
.looping(looping: bool)

/// Sets the snap index of an uncontrolled carousel when it is mounted. It is
/// clamped to the available snaps. The default is 0.
.default_value(index: usize)

/// Sets the snap index of a controlled carousel. Navigation publishes the
/// message from `.on_value_change(..)` without changing it.
.value(index: usize)

/// Sets the message published with the new snap index. Navigation works
/// without it.
.on_value_change(on_change: impl Fn(usize) -> Message)

/// Disables the controls, dragging, the keyboard and autoplay. A disabled
/// ancestor disables it too.
.disabled(disabled: bool)

/// Advances to the next snap after each `delay`. A zero delay turns autoplay
/// off, which is the default. Hovering pauses it. Dragging or focusing a slide
/// stops it.
.autoplay(delay: Duration)

/// Stops autoplay when the pointer enters the carousel. The default is
/// `false`.
.stop_on_hover(stop: bool)

/// Adds a snap counter below the track. The default is `false`.
.caption(visible: bool)

/// Replaces the content of the previous and next buttons. The defaults are
/// chevron icons.
.controls(
    previous: impl Fn() -> impl Into<View>,
    next: impl Fn() -> impl Into<View>,
)

/// Returns the number of snap positions. It can differ from the number of
/// slides.
.snap_count() -> usize
```

For a caption with the app's own text, keep the index in a user `Component` and update it from `.on_value_change(..)`. Inherited settings are passed on to the content of the controls, and messages from that content are still published.

### Keyboard and pointer

Tab moves to a navigation button. Left and Right move in either orientation, and Enter or Space presses the focused button. The pointer and touch drag the track. Without looping the end controls are disabled at the ends. Resizing changes the geometry only. Slide indices and child state are preserved.
