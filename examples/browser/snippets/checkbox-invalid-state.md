```rust
use icedcn::widget::{checkbox, field, text};
use icedcn::{Pixels, theme};

field(checkbox().style(theme::checkbox::Invalid))
    .orientation(field::Horizontal)
    .label(
        text::label("Accept terms and conditions")
            .line_height(Pixels(19.25))
            .style(theme::text::Destructive),
    )
    .width(224)
```
