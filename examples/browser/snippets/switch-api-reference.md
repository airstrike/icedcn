## API Reference

### `switch()`

```api
/// Creates an uncontrolled switch that is off.
switch() -> Switch

/// Sets whether an uncontrolled switch starts on. The default is `false`.
.default_checked(checked: bool)

/// Sets the state of a controlled switch. A click publishes the message from
/// `.on_checked_change(..)` without changing the state.
.checked(checked: bool)

/// Sets the message published with the new state on every toggle.
.on_checked_change(on_change: impl Fn(bool) -> Message)

/// Disables the switch and removes it from Tab traversal. A disabled ancestor
/// also disables it.
.disabled(disabled: bool)

/// Sets the opacity of the track and thumb of a disabled switch on WGPU. The
/// label retains its disabled text style.
.disabled_opacity(opacity: f32)

/// Adds a label beside the switch.
.label(label: impl IntoFragment)

/// Sets the outer width. The default is `Shrink`.
.width(width: impl Into<Length>)

/// Sets the track size: `switch::Size::Default` (32 × 18.4px) or
/// `switch::Size::Sm` (24 × 14px). The default is `switch::Size::Default`.
.size(size: impl Into<switch::Size>)

/// Sets the width and height of the track for a style without one of the Nova
/// sizes. The thumb is sized by the style's `padding_ratio`.
.track(width: impl Into<Pixels>, height: impl Into<Pixels>)

/// Sets the style: `switch::Default`, `switch::Invalid`, `switch::Disabled` or
/// a tweaked `Spec`. The default is `switch::Default`.
.style(style: impl Into<theme::switch::StyleFn>)
```

The thumb slides between the on and off positions.

### Labels and keyboard input

Inside `field(switch()).label("...")`, a press on the label toggles the switch. With `.card()` the whole field toggles it. Tab moves focus to an enabled switch. Enter or Space toggles the focused switch. A press is canceled when the pointer leaves the switch before release.
