```rust
use crate::icon;
use iced::Fill;
use icedcn::Size;
use icedcn::widget::{avatar, button, column, item};

column![
    item![
        item::media(
            avatar(Some(evilrabbit_handle()))
                .fallback("ER")
                .size(avatar::Lg),
        ),
        item::content![
            item::title("Evil Rabbit"),
            item::description("Last seen 5 months ago"),
        ],
        item::actions([button(icon::plus())
            .rounded()
            .square()
            .size(Size::Sm)
            .style(button::Outline)]),
    ]
    .style(item::Outline),
    item![
        item::media(avatar::group([
            avatar(Some(alex_handle())).fallback("AC"),
            avatar(Some(maxleiter_handle())).fallback("LR"),
            avatar(Some(evilrabbit_handle())).fallback("ER"),
        ])),
        item::content![
            item::title("No Team Members"),
            item::description(
                "Invite your team to collaborate on this project.",
            ),
        ],
        item::actions([button("Invite")
            .style(button::Outline)
            .size(Size::Sm)]),
    ]
    .style(item::Outline),
]
.spacing(24)
.width(Fill)
.max_width(448.0)
```
