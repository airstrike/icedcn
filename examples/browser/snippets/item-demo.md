```rust
use crate::icon;
use iced::Fill;
use icedcn::Size;
use icedcn::widget::{button, column, item};

#[derive(Debug, Clone)]
enum Message {
    Open,
}

column![
    item![
        item::content![
            item::title("Basic Item"),
            item::description("A simple item with title and description."),
        ],
        item::actions([button("Action")
            .style(button::Outline)
            .size(Size::Sm)]),
    ]
    .style(item::Outline),
    item![
        item::media(icon::badge_check().size(20)),
        item::content![item::title("Your profile has been verified.")],
        item::actions([icon::chevron_right().size(16)]),
    ]
    .style(item::Outline)
    .size(item::Size::Sm)
    .on_press(Message::Open),
]
.spacing(24)
.width(Fill)
.max_width(448.0)
```
