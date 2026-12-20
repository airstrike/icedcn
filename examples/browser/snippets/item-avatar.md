```rust
use crate::icon;
use icedcn::widget::{avatar, button, column, item};
use icedcn::{Fill, Size};

column![
    item![
        item::media(
            avatar(evilrabbit_handle())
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
            avatar(alex_handle()).fallback("AC"),
            avatar(maxleiter_handle()).fallback("LR"),
            avatar(evilrabbit_handle()).fallback("ER"),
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
