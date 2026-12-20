### Field

```api
/// Creates a field around one control.
field(content: impl Into<View>) -> Field

/// Sets the layout: `Vertical` or `Horizontal`. In a horizontal field the
/// control is placed before the label and the helper text. The default is
/// `Vertical`.
.orientation(orientation: impl Into<Orientation>)

/// Places the control after the text in a horizontal field.
.control_last()

/// Stacks the content below a container width of 448px and places it in a row
/// at wider sizes.
.responsive()

/// Sets the gap between the control and its text. The default is 8px.
.spacing(spacing: impl Into<Pixels>)

/// Sets the outer width. Give an input or a select `.width(Fill)` to stretch
/// the control.
.width(width: impl Into<Length>)

/// Disables the control and its descendants. The default is `false`.
.disabled(disabled: bool)

/// Draws the field as a bordered card with 10px padding. A checkable control is
/// activated by a press anywhere on the card. The card is tinted while the
/// control is checked.
.card()
```
