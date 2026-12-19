```rust
use crate::icon;
use icedcn::Fill;
use icedcn::widget::{column, item};

#[derive(Debug, Clone)]
enum Message {
    Open,
    OpenUrl(&'static str),
}

column![
    item![
        item::content![
            item::title("Visit our documentation"),
            item::description("Learn how to get started with our components.")
        ],
        item::actions([icon::chevron_right().size(16)])
    ]
    .on_press(Message::Open),
    item![
        item::content![
            item::title("External resource"),
            item::description("Opens the project in your browser.")
        ],
        item::actions([icon::external_link().size(16)])
    ]
    .style(item::Outline)
    .on_press(Message::OpenUrl(
        "https://github.com/airstrike/icedcn"
    ))
]
.spacing(16)
.width(Fill)
.max_width(448.0)
```
