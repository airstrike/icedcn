```rust
use icedcn::theme::alpha;
use icedcn::widget::{checkbox, field, text};
use icedcn::{Pixels, theme};

field(checkbox().disabled(true))
    .orientation(field::Horizontal)
    .disabled(true)
    .label(
        text::label("Enable notifications")
            .line_height(Pixels(19.25))
            .style(theme::text::Foreground + alpha(0.5)),
    )
    .width(224)
```
