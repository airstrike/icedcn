## API Reference

### `input_otp(length)`

```api
/// Creates a code input of `length` slots. The minimum is 1.
input_otp(length: usize) -> InputOtp

/// Separates runs of `count` slots with a dash. By default the slots form one
/// run.
.group_size(count: usize)

/// Sets the characters accepted: `Pattern::Digits` for digits and
/// `Pattern::Alphanumeric` for letters and digits. The default is
/// `Pattern::Any`, printable ASCII.
.pattern(pattern: input_otp::Pattern)

/// Sets the code of an uncontrolled input when it is mounted.
.default_value(value: impl Into<String>)

/// Sets the code of a controlled input.
.value(value: impl Into<String>)

/// Sets the message published with the full code after each edit.
.on_value_change(on_change: impl Fn(String) -> Message)

/// Disables typing, pasting and keyboard focus.
.disabled(disabled: bool)

/// Draws the invalid border and focus ring.
.invalid(invalid: bool)

/// Sets the width and height of each slot in pixels. The default is 32 by 32.
.cell_size(width: f32, height: f32)
```
