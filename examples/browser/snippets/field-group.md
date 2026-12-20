```rust
use icedcn::View;
use icedcn::theme::text::Muted;
use icedcn::widget::{
    checkbox, column, field, rich_text, separator, span, text,
};
use icedcn::{Fill, Horizontal};

fn notifications<'a, Message: Clone + 'a>(
    manage: Message,
) -> View<'a, Message> {
    let description = rich_text([
        span("Get notified when tasks you've created have updates. "),
        span("Manage tasks").link("#tasks").underline(true),
    ])
    .on_link_click(move |_| manage.clone())
    .size(14)
    .line_height(1.5)
    .width(Fill)
    .style(Muted);
    let notifications = field::group(
        ["Push notifications", "Email notifications"].map(|name| {
            field(checkbox())
                .orientation(Horizontal)
                .label(text::small(name))
        }),
    )
    .spacing(12);
    field::group![
        column![
            field::label("Responses"),
            text::muted(
                "Get notified when ChatGPT responds to requests that take \
                 time, like research or image generation."
            )
            .line_height(1.5),
        ]
        .width(Fill)
        .spacing(8),
        field(checkbox().default_checked(true).disabled(true))
            .orientation(Horizontal)
            .label(text::muted("Push notifications")),
        separator(),
        column![field::label("Tasks"), description]
            .width(Fill)
            .spacing(8),
        notifications,
    ]
    .width(320)
    .into()
}
```
