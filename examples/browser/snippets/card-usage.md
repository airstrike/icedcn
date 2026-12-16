## Usage

```rust
use iced::Fill;
use icedcn::widget::{column, text};
use icedcn::{View, card};

fn preview() -> View<'static> {
    card(
        column![
            card::header("Card Title")
                .description("Card Description")
                .action(text::small("Card Action")),
            card::content(text::small("Card Content")),
            card::footer(text::small("Card Footer")),
        ]
        .width(Fill),
    )
    .width(Fill.max(384))
    .into()
}
```
