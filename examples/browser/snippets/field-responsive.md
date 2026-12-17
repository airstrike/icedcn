```rust
use icedcn::View;
use icedcn::widget::{Field, Input};
use icedcn::widget::{button, field};

fn profile<'a, Message: Clone + 'a>(
    name: Field<Input<'a, Message>>,
    submit: Message,
) -> View<'a, Message> {
    field::set(
        field::legend("Profile"),
        Some("Fill in your profile information."),
        field::group![
            name.responsive()
                .description("Provide your full name for identification"),
            field::actions![
                button("Submit").on_press(submit),
                button("Cancel").style(button::Outline),
            ],
        ],
    )
    .max_width(512.)
    .into()
}
```

Give the input a preferred width, such as `.width(192)`, and pass its labeled field and submit message. The compact layout stretches the control to the available width. Use the same message with the input’s `.on_submit(...)` for keyboard submission.
