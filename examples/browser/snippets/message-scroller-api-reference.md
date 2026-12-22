## API Reference

### Scroller

```api
/// Creates a vertical transcript of keyed rows.
scroller(items: impl IntoIterator<Item = scroller::Item>) -> Scroller

/// Sets the position of the first layout: `Position::Start`, `Position::End`
/// or `Position::LastAnchor`. The default is `Position::LastAnchor`.
.default_scroll_position(position: scroller::Position)

/// Follows new output at the live edge. The default is `false`.
.auto_scroll(follow: bool)

/// Sets the distance between an anchor and the padded top edge. The default is
/// 16px.
.scroll_margin(px: f32)

/// Keeps part of the preceding exchange in view above a new anchor. The
/// default is 0px.
.previous_item_peek(px: f32)

/// Keeps the same row at the same offset when earlier rows are prepended. The
/// default is `true`.
.preserve_scroll_on_prepend(preserve: bool)

/// Sets the height of the viewport. The default is `Fill`.
.height(height: impl Into<Length>)

/// Sets the gap between rows. The default is 12px.
.spacing(px: f32)

/// Sets the padding around the rows. The default is 16px.
.padding(px: f32)

/// Sets the ID used by `scroller::scroll_to` and focus operations.
.id(id: impl Into<Id>)

/// Sets the message published with the visible keys, the current anchor and
/// whether the viewport can scroll.
.on_reader_change(on_change: impl Fn(scroller::Reader) -> Message)

/// Adds a floating button above the viewport that is animated in while
/// `visible` is `true`. `icon` receives the icon size. `press` is published
/// when the button is pressed.
.end_button(
    visible: bool,
    icon: impl Fn(f32) -> impl Into<View>,
    press: Message,
)

/// Shows your own control in place of the end button, at its own size and with
/// its own presses. The scroller places it and fades it in and out.
.end_control(visible: bool, control: impl Into<View>)

/// Fades the bottom of the viewport into a solid background while more content
/// follows.
.fade_to(background: fn(&Theme) -> Color)

/// Returns a task that scrolls the viewport to `Target::Start`, `Target::End`
/// or `Target::Item(key)`. The animation is `Animation::Instant` or
/// `Animation::Smooth`.
scroller::scroll_to(
    id: impl Into<Id>,
    target: scroller::Target,
    animation: scroller::Animation,
) -> Task<Message>
```

### Item

```api
/// Creates a row. The key must be unique within the viewport.
scroller::item(key: u64, content: impl Into<View>) -> scroller::Item

/// Marks the row as the start of a turn. The default is `false`.
.anchor(is_anchor: bool)
```

### Reader

`can_scroll_up` and `can_scroll_down` are booleans. `current_anchor: Option<u64>` is the key of the last anchor at or above the reading line. `visible: Vec<u64>` contains the keys of the rows that intersect the reading area below that line.
