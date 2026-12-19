```rust
use icedcn::widget::{badge, field, input, row, space};
use icedcn::{Center, Fill, View};

field(input("https://api.example.com/webhook").width(Fill))
    .label(View::from(
        row![
            field::label("Webhook URL"),
            space::horizontal(),
            badge("Beta").style(badge::Secondary),
        ]
        .align_y(Center)
        .width(Fill),
    ))
    .width(320)
```
