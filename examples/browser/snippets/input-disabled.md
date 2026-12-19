```rust
use icedcn::theme::alpha;
use icedcn::widget::{field, input};
use icedcn::{Fill, theme};

field(input("Email").width(Fill))
    .label(field::label("Email").style(theme::text::Foreground + alpha(0.5)))
    .description("This field is currently disabled.")
    .disabled(true)
    .width(320)
```
