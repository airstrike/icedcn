### Header

```api
/// Creates the row above the content. A string is used as the title. A
/// `code_block::title(..)`, a button or any `View` is also accepted.
code_block::header(
    title: impl Into<code_block::HeaderItem>,
) -> code_block::Header

/// Sets the actions at the end of the row. A single button can be passed.
.actions(actions: impl Into<code_block::Actions>)
```
