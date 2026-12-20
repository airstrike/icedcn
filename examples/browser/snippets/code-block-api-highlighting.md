### Show More

```api
/// Clips the content to `height` and adds a Show more button that expands it.
/// Returns a `Collapsible`. Use `.open(..)` to set the open state and
/// `.on_open_change(..)` to report changes.
code_block::show_more(
    height: impl Into<Pixels>,
    block: impl Fn() -> CodeBlock,
) -> Collapsible
```

The content's height or maximum height applies when expanded. In a block without a footer the button is centered in a new footer. Otherwise it is added after the footer's children.
