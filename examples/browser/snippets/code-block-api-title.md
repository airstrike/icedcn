### Title

```api
/// Creates a title for a file name or a label. A label that does not fit is
/// truncated.
code_block::title(
    label: impl Into<code_block::TitleItem>,
) -> code_block::Title

/// Sets an icon before the label. The icon is drawn at 14px and placed 6px
/// from the label.
.icon(icon: impl Into<Text>)
```
