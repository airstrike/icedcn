```rust
use icedcn::widget::{field, input};
use icedcn::{Fill, theme};

field(
    input("you@example.com")
        .width(Fill)
        .style(theme::text_input::Invalid),
)
.label("Email")
.error("Please enter a valid email address.")
```
