### ButtonGroup

A container that groups related buttons together with consistent styling. Construct it with `button::group![...]`, or `button::group(children)` over an iterator of controls of the same type.

| Builder | Type | Default |
| --- | --- | --- |
| `.orientation(...)` | `Horizontal` or `Vertical` | `Horizontal` |
| `.width(...)` | `impl Into<Length>` | `Length::Shrink` |

```rust
use icedcn::{View, widget::button};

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

Nest multiple button groups to create complex layouts with spacing. See Nested for more details. Buttons, inputs, selects and input groups consume the joining context through `Compose`. Tooltips and popup triggers preserve that context; popup content starts a separate surface. Inherited size and disabled state continue through nested groups.
