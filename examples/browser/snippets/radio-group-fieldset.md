```rust
use icedcn::widget::{field, radio_group, text};
use icedcn::{Horizontal, View};

fn subscription_plan<'a, Message: Clone + 'static>() -> View<'a, Message> {
    let plans = [
        ("monthly", "Monthly ($9.99/month)"),
        ("yearly", "Yearly ($99.99/year)"),
        ("lifetime", "Lifetime ($299.99)"),
    ];
    field::set(
        field::label("Subscription Plan"),
        Some("Yearly and lifetime plans offer significant savings."),
        radio_group(move |g| {
            field::group(plans.map(|(id, name)| {
                field(g.item(id))
                    .orientation(Horizontal)
                    .label(text::small(name))
            }))
            .spacing(8)
        })
        .default_value("monthly"),
    )
    .max_width(320.)
    .into()
}
```
