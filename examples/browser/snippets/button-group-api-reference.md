### Group

```api
/// Groups controls of one type and joins their borders.
button::group(
    children: impl IntoIterator<Item = impl Into<View>>,
) -> button::Group

/// Groups controls of different types.
button::group![child: impl Into<View>, ..] -> button::Group

/// Sets the axis: `Horizontal` or `Vertical`. The default is `Horizontal`.
.orientation(orientation: impl Into<Orientation>)

/// Sets the width. The default is `Length::Shrink`.
.width(width: impl Into<Length>)
```

```rust
use icedcn::View;
use icedcn::widget::button;

pub fn actions<'a>() -> View<'a> {
    button::group![button("Button 1"), button("Button 2")].into()
}

pub fn nested<'a>() -> View<'a> {
    button::group![
        button::group![button("Button 1")],
        button::group![button("Button 2")],
    ]
    .into()
}
```

Nested groups are placed 8px apart. See Nested for more details. In a group the borders of buttons, inputs, selects and input groups are joined. Borders remain joined through tooltips and popup triggers. Popup content is a separate surface. Inherited size and disabled state are passed on through nested groups.
