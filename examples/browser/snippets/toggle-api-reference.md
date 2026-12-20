## API Reference

### `toggle(content)`

```api
/// Creates an uncontrolled toggle that is off.
toggle(content: impl Into<View>) -> Toggle

/// Creates a toggle with its children in a row with a 4px gap.
toggle![child: impl Into<View>, ..] -> Toggle

/// Sets whether an uncontrolled toggle starts pressed. The default is
/// `false`.
.default_pressed(pressed: bool)

/// Sets the state of a controlled toggle. A press publishes the message from
/// `.on_pressed_change(..)` without changing the state.
.pressed(pressed: bool)

/// Sets the message published with the new state on every press.
.on_pressed_change(on_change: impl Fn(bool) -> Message)

/// Disables the toggle. It is drawn at half opacity. A disabled ancestor also
/// disables it.
.disabled(disabled: bool)

/// Sets the size: `Size::Sm` (28px), `Size::Default` (32px) or `Size::Lg`
/// (36px). The default is `Size::Default`.
.size(size: impl Into<Size>)

/// Sets the style: `toggle::Default`, `toggle::Outline` or a tweaked `Spec`.
/// The default is `toggle::Default`.
.style(style: impl Into<theme::toggle::Spec>)
```

A press on a linked field label presses the toggle.
