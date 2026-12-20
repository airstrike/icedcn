### Line

```api
/// Creates one line of code. The diff marker is drawn separately from the
/// content.
code_block::line(content: impl Into<View>) -> code_block::Line

/// Sets the state: `code_block::Added`, `Removed` or `Highlighted`. The default
/// is `LineStyle::Default`.
.style(style: code_block::LineStyle)
```
