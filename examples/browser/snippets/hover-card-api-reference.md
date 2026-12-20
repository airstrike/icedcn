## API Reference

### `hover_card(trigger, content)`

```api
/// Creates a card that opens next to `trigger` after the pointer has rested on
/// the trigger for the open delay.
hover_card(trigger: impl Into<View>, content: impl Into<View>) -> HoverCard

/// Sets the time before the card opens. The default is 700ms.
.open_delay(delay: Duration)

/// Sets the time before the card closes after the pointer leaves. The default
/// is 300ms.
.close_delay(delay: Duration)

/// Sets the preferred side of the trigger. The card is flipped when there is no
/// room. The default is `hover_card::Side::Bottom`.
.side(side: hover_card::Side)

/// Sets the alignment with the trigger: `Align::Start`, `Align::Center` or
/// `Align::End`. The default is `Align::Center`.
.align(align: hover_card::Align)

/// Sets the gap between the trigger and the card. The default is 4px.
.side_offset(offset: impl Into<Pixels>)

/// Sets the width of the card. The default is 256px.
.width(width: impl Into<Pixels>)

/// Sets the padding of the card. The default is 10px.
.padding(padding: impl Into<Padding>)

/// Sets the style of the card. The default is the popover surface.
.style(style: fn(&Theme) -> container::Style)

/// Sets the open state of a controlled card. Hovering publishes the message
/// from `.on_open_change(..)` without changing the state.
.open(open: bool)

/// Sets the message published with the new open state when hovering or
/// dismissal requests a change.
.on_open_change(on_change: impl Fn(bool) -> Message)
```

The pointer can cross the gap into the card. The card closes after the pointer has left both the trigger and the card for the close delay or on Escape. Keyboard focus does not open the card.
