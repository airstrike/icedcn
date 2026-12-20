### Actions

```api
/// Creates an actions group with one button. Buttons are `Size::Xs` unless set
/// otherwise.
code_block::actions(child: impl Into<View>) -> code_block::Actions

/// Adds a button after the others. Buttons are placed 4px apart and must be
/// of one type.
.push(child: impl Into<View>)

/// Creates actions from buttons of different types.
code_block::actions![child: impl Into<View>, ..] -> code_block::Actions
```

In a header the actions are placed at the end of the row. Actions passed to the block's `.actions(..)` are drawn over the content. A ghost button in the header is muted except while hovered or pressed.
