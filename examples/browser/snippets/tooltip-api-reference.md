## API Reference

### Tooltip

```api
/// Creates a small panel with an arrow. It is shown while `trigger` is hovered
/// or has keyboard focus. The panel is moved to stay in the window. Escape
/// hides it.
tooltip(trigger: impl Into<View>, content: impl Into<View>) -> Tooltip

/// Sets the side of the trigger: `Side::Top`, `Side::Right`, `Side::Bottom`
/// or `Side::Left`. The default is `Side::Top`.
.side(side: tooltip::Side)

/// Sets the alignment with the trigger: `Align::Start`, `Align::Center` or
/// `Align::End`. The default is `Align::Center`.
.align(align: tooltip::Align)

/// Sets the gap to the trigger. The arrow is included. The default is 10px.
.side_offset(offset: impl Into<Pixels>)

/// Sets how long the pointer must rest on the trigger before the tooltip is
/// shown. The default is zero.
.delay(delay: Duration)

/// Sets the padding around the hint. The default is 6px vertically and 12px
/// horizontally.
.padding(padding: impl Into<Padding>)

/// Sets whether the tooltip is shown while the trigger has keyboard focus.
/// With `false` it is shown only while the pointer rests on the trigger. The
/// default is `true`.
.show_on_focus(show: bool)

/// Sets whether an uncontrolled tooltip starts open. The default is `false`.
.default_open(open: bool)

/// Sets the visibility of a controlled tooltip. Hovering publishes the
/// message from `.on_open_change(..)` without changing the visibility.
.open(open: bool)

/// Sets the message published when a change of visibility is requested by
/// hover or dismissal.
.on_open_change(on_change: impl Fn(bool) -> Message)

/// Sets the style of the panel. The arrow continues its background and its
/// border. The default is a rounded panel in the foreground color.
.style(style: fn(&Theme) -> container::Style)
```

A press on the trigger hides its tooltip and runs the trigger's action. A touch tap activates the trigger. The tooltip of a disabled button is still shown on hover. The button is skipped by keyboard traversal.
