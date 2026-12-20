### Footer

```api
/// Creates the muted row below the content with one child. The child can be a
/// Show More button.
code_block::footer(child: impl Into<View>) -> code_block::Footer

/// Adds a child after the others. Children are placed 8px apart and must be
/// of one type.
.push(child: impl Into<View>)

/// Sets the horizontal alignment of the children. The default is `Left`.
.align_x(align: impl Into<Horizontal>)
```
