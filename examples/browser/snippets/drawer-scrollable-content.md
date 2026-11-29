```rust
use iced::widget::scrollable;
use iced::{Fill, Widget};
use icedcn::View;
use icedcn::widget::{button, column, drawer, text};

drawer(
    move |d| d.trigger(button(label).style(button::Outline)),
    |d| {
        let body = column::Column::with_children(
            (0..10).map(|_| text(LOREM).size(14).into()),
        )
        .spacing(16)
        .padding([0, 16]);
        column![
            drawer::header("Move Goal", "Set your daily activity goal."),
            scrollable(View::from(body).compose())
                .height(Fill)
                .boxed(),
            drawer::footer([
                d.close(button("Submit").width(Fill)),
                d.close(
                    button("Cancel")
                        .style(button::Outline)
                        .width(Fill)
                )
            ])
        ]
        .width(Fill)
        .into()
    },
)
.side(side)
.height_fraction(fraction)
.into()
```
