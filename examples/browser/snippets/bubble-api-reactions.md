### Reactions

```api
/// Sets the reactions drawn over the edge given by `side`. Their alignment is
/// set by `align`. The content can be text, a row, a button, a tooltip or a
/// popover.
.reactions(content: impl Into<View>, align: Horizontal, side: Vertical)

/// Sets the space around the reactions. The default is `[2, 6]`. Use zero for
/// reactions that hold buttons.
.reaction_padding(padding: impl Into<Padding>)
```

Set `align` to `Left` or `Right` to place the reactions 12px from the edge of the bubble. `side` is `Top` or `Bottom`. The reactions are moved past the edge by 75% of their height and are drawn with a 3px ring in the card color. The reactions add no height to the conversation row, so leave vertical space between bubbles. Labels and text alternatives are covered under Accessibility.
