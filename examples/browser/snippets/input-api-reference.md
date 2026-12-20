## API Reference

### `input(placeholder)`

```api
/// Creates an empty, uncontrolled input. The text typed by the user is kept in
/// the widget tree. The placeholder can be owned or borrowed.
input(placeholder: impl IntoFragment) -> Input

/// Sets the height and text size. The default is `Size::Default`.
.size(size: impl Into<Size>)

/// Sets the text size independently of the height. The default depends on the
/// size.
.text_size(size: f32)

/// Sets the width. The default is `Shrink`. `Fill` sets the width to that of
/// the parent.
.width(width: impl Into<Length>)

/// Sets the padding around the text. It takes precedence over the size and
/// group defaults.
.padding(padding: impl Into<Padding>)

/// Sets the horizontal alignment of the text. The default is left.
.align_x(alignment: impl Into<Horizontal>)

/// Sets the text of an uncontrolled input when it is mounted. The default is
/// empty.
.default_value(value: impl IntoFragment)

/// Sets the text of a controlled input. Edits publish the message from
/// `.on_input(..)` without changing the text. Without `.on_input(..)` the input
/// is read-only.
.value(value: impl IntoFragment)

/// Sets the message published with the full text after each edit, in either
/// mode.
.on_input(on_input: impl Fn(String) -> Message)

/// Masks the characters, as in a password field. The message from
/// `.on_input(..)` contains the unmasked text. The default is `false`.
.secure(secure: bool)

/// Disables the input. A disabled ancestor, such as a disabled field, disables
/// it too.
.disabled(disabled: bool)

/// Sets the message published when Enter is pressed.
.on_submit(message: Message)

/// Sets the message published when the input gains focus.
.on_focus(message: Message)

/// Sets the message published when the input loses focus.
.on_blur(message: Message)

/// Sets the widget ID used by focus operations.
.id(id: impl Into<Id>)

/// Sets the style: `theme::text_input::Default`, `theme::text_input::Invalid`
/// or a tweaked `theme::text_input::Spec`. The default is
/// `theme::text_input::Default`.
.style(style: impl Into<theme::text_input::StyleFn>)
```

### `Size`

| Variant | Height | Notes |
| --- | --- | --- |
| `Size::Xs` | 24px | Extra-compact controls. |
| `Size::Sm` | 28px | Compact form rows. |
| `Size::Default` | 32px | Standard height. |
| `Size::Lg` | 36px | Larger touch targets. |

### Validation

`.style(theme::text_input::Invalid)` draws the destructive border and ring even when the input is not focused.

A file input still requires a separate file picker. In `field(input(...)).label(...)` a press on the label focuses the input.
