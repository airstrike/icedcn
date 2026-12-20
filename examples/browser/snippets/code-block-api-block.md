### CodeBlock

```api
/// Creates a block. The content is a string, a list of `code_block::line`s or
/// `code_block::content(..)`.
code_block(content: impl Into<code_block::Content>) -> CodeBlock

/// Sets the row above the content.
.header(header: code_block::Header)

/// Sets actions drawn over the content. A single button can be passed.
.actions(actions: impl Into<code_block::Actions>)

/// Sets the row below the content.
.footer(footer: code_block::Footer)

/// Sets the style: `code_block::Default` or `code_block::Destructive`. Either
/// can be modified with a tweak such as `Destructive + Bg::Muted`. The default
/// is `code_block::Default`.
.style(style: impl Into<code_block::Spec>)

/// Sets the size. `Size::Sm` has tighter padding and 12px code for tool
/// output. The default is `Size::Default`.
.size(size: impl Into<Size>)
```

Floating actions are drawn at the top end of the content while the block is hovered or focused.
