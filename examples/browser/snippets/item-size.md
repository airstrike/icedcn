```rust
use crate::icon;
use iced::Fill;
use icedcn::View;
use icedcn::widget::{column, item};

fn inbox<'a>(title: &'a str, description: &'a str) -> item::Item<View<'a>> {
    item![
        item::media(icon::inbox()).style(item::Icon),
        item::content![
            item::title(title),
            item::description(description),
        ],
    ]
}

column![
    inbox(
        "Default Size",
        "The standard size for most use cases."
    )
    .style(item::Outline),
    inbox(
        "Small Size",
        "A compact size for dense layouts."
    )
    .style(item::Outline)
    .size(item::Size::Sm),
    inbox(
        "Extra Small Size",
        "The most compact size available."
    )
    .style(item::Outline)
    .size(item::Size::Xs),
]
.spacing(24)
.width(Fill)
.max_width(448.0)
```
