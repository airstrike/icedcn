```rust
use crate::icon;
use icedcn::theme::text::Muted;
use icedcn::theme::text::destructive;
use icedcn::widget::text::LineHeight;
use icedcn::widget::{alert_dialog, button, column, rich_text, span};
use icedcn::{Center, Fill, Size};

alert_dialog(
    |a| a.trigger(button("Delete Chat").style(button::Destructive)),
    |a| {
        column![
            a.header_content(
                "Delete chat?",
                rich_text([
                    span(
                        "This will permanently delete this chat \
                          conversation. View "
                    ),
                    span("Settings")
                        .link("#settings")
                        .underline(true),
                    span(" delete any memories saved during this chat."),
                ])
                .on_link_click(|_| Message::ScrollToTop)
                .selectable(true)
                .size(14)
                .line_height(LineHeight::Absolute(20.0.into()))
                .align_x(Center)
                .style(Muted),
            )
            .media(
                icon::trash_2()
                    .size(24)
                    .line_height(1.0)
                    .style(|theme| destructive(theme).into())
            )
            .media_style(alert_dialog::Destructive),
            a.footer([
                a.cancel(button("Cancel").style(button::Outline)),
                a.action(button("Delete").style(button::Destructive)),
            ]),
        ]
        .width(Fill)
    },
)
.size(Size::Sm)
```
