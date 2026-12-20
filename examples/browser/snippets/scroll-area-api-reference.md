## API Reference

### `scroll_area(content)`

```api
/// Creates a vertical viewport over `content`. Interactive widgets may be
/// included in the content. Set a height to bound the viewport.
scroll_area(content: impl Into<View>) -> Scrollable

/// Sets the scroll direction. Pass `Direction::Horizontal(scroll_area::bar())`
/// for horizontal scrolling, or `Direction::Both { vertical, horizontal }`
/// with a scrollbar for each axis. The default is vertical.
.direction(direction: impl Into<Direction>)

/// Sets the width. The default is `Shrink`.
.width(width: impl Into<Length>)

/// Sets the height. The default is `Shrink`.
.height(height: impl Into<Length>)

/// Sets the widget id that scroll operations target.
.id(id: impl Into<Id>)

/// Sets the message published with the new `Viewport` when the viewport
/// changes. Its offset is read with `.absolute_offset()`.
.on_scroll(on_scroll: impl Fn(Viewport) -> Message)

/// Sets when the scrollbars are drawn: `Visibility::Hover` while the pointer
/// is over the area, `Visibility::Scroll` while it scrolls,
/// `Visibility::Auto` while the content overflows, or `Visibility::Always`.
/// The default is `Visibility::Hover`.
.visibility(visibility: impl Into<Visibility>)

/// Sets how long an idle scrollbar is drawn before it is hidden under
/// `Visibility::Hover` and `Visibility::Scroll`. The default is 600ms.
.hide_delay(delay: impl Into<Duration>)

/// Fades a hidden scrollbar out over `duration`. By default it is hidden at
/// once. `scrollable::FADE` is 200ms.
.fade(duration: impl Into<Duration>)

/// Sets the space between the scrollbar and the content. Layout space is
/// reserved for the scrollbar and it is always drawn.
.spacing(spacing: impl Into<Pixels>)

/// Anchors the vertical scroll position to `Anchor::Start` or `Anchor::End`.
.anchor_y(anchor: Anchor)

/// Anchors the horizontal scroll position to `Anchor::Start` or `Anchor::End`.
.anchor_x(anchor: Anchor)

/// Enables auto-scrolling with the middle mouse button. The default is
/// `false`.
.auto_scroll(auto_scroll: bool)

/// Sets the style of the rails and scrollers.
.style(style: impl Fn(&Theme, scrollable::Status) -> scrollable::Style)

/// Returns a 10px scrollbar for a horizontal or two-axis direction.
scroll_area::bar() -> Scrollbar
```
