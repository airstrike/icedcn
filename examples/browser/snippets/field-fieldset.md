```rust
use iced::Fill;
use icedcn::View;
use icedcn::widget::{field, input, row};

fn address<'a, Message: Clone + 'a>(text_size: f32) -> View<'a, Message> {
    let address = |label, hint| {
        field(input(hint).width(Fill).text_size(text_size))
            .label(label)
            .width(Fill)
    };
    field::set(
        field::legend("Address Information"),
        Some("We need your address to deliver your order."),
        field::group![
            address("Street Address", "123 Main St"),
            row![address("City", "New York"), address("Postal Code", "90502")]
                .width(Fill)
                .spacing(16),
        ],
    )
    .max_width(384.)
    .into()
}
```

The `text_size` parameter lets the caller apply its viewport’s input typography.
