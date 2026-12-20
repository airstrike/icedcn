### Copy Button

```api
/// Creates a ghost icon button that copies `value` to the clipboard. The value
/// is the complete text, including any hidden lines.
code_block::copy_button(
    value: impl Into<Cow<str>>,
) -> code_block::CopyButton

/// Disables copying. Use this while a stream is incomplete. The default is
/// `false`.
.disabled(value: bool)
```

A check is drawn for two seconds after the clipboard confirms the copy.
