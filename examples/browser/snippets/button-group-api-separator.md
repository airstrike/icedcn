### Separator

```api
/// Creates a 1px divider for a group. The default orientation is vertical.
button::group::separator() -> group::Separator

/// Sets the axis of the separator. It does not depend on the axis of the group.
.orientation(orientation: impl Into<Orientation>)
```

```rust
use icedcn::View;
use icedcn::widget::button;
use icedcn::widget::button::group;

pub fn actions<'a>() -> View<'a> {
    button::group![button("Button 1"), group::separator(), button("Button 2")]
        .into()
}
```
