### Error

```api
/// Sets the error. A string is drawn in the destructive color. A `Text` or a
/// `View` is drawn with its own style.
.error(error: impl field::IntoError)

/// Sets the error only when `error` is `Some`.
.error_maybe(error: Option<impl field::IntoError>)
```

The control's invalid style must be set separately from the error. Set it on the control when the same condition holds. Omit the error when the value passes validation.
