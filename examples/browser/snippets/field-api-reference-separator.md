### Separator

```api
/// Places buttons of one type in a row at widths of 448px or more. Below that
/// width the buttons are stacked. Buttons are placed 8px apart.
field::actions(children: impl IntoIterator<Item = impl Into<View>>) -> Column

/// Places buttons of different types.
field::actions![child: impl Into<View>, ..] -> Column
```

Place `separator()` between groups of fields.
