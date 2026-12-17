```rust
use iced::alignment::Horizontal::Right;
use iced::alignment::Vertical::Bottom;
use iced::{Fill, border};
use icedcn::View;
use icedcn::theme::Token;
use icedcn::widget::bubble::{
    Destructive, Ghost, Muted, Outline, Secondary, Tinted,
};
use icedcn::widget::{bubble, column, container, rich_text, span, text};

fn example() -> View<'static> {
    frame(
        column![
            bubble("This is the default primary bubble."),
            bubble("This is the secondary variant.")
                .style(Secondary)
                .align(Right),
            bubble(
                "This one is muted. It uses a lower emphasis color for the \
                    chat bubble."
            )
            .style(Muted)
            .reactions("👍", Right, Bottom),
            bubble(
                "This one is tinted. The tint is a softer color derived from \
                 the primary color."
            )
            .style(Tinted)
            .align(Right),
            bubble("We can also use an outlined variant.").style(Outline),
            bubble("Or a destructive variant with a reaction.")
                .style(Destructive)
                .align(Right)
                .reactions("🔥", Right, Bottom),
            bubble(ghost_text()).style(Ghost)
        ]
        .spacing(48)
        .width(Fill),
    )
}

fn frame<'a>(body: impl Into<View<'a>>) -> View<'a> {
    container(body)
        .padding([48, 0])
        .width(Fill)
        .max_width(384)
        .into()
}

fn ghost_text() -> View<'static> {
    let code = span("code")
        .font("Geist Mono")
        .size(12.25)
        .color(Token::Foreground)
        .background(Token::Muted)
        .border(border::rounded(4))
        .padding([1, 4]);

    column![
        rich_text![
            "Ghost bubbles work for assistant text, ",
            span("markdown").bold(),
            ", and other content that should not be framed."
        ]
        .size(14)
        .line_height(1.625),
        rich_text![
            "This is perfect for assistant messages that should not have \
             a frame and can take the full width of the container. You \
             can also render ",
            code,
            " in it."
        ]
        .size(14)
        .line_height(1.625),
        text(
            "Ghost bubbles are full width and can take the full width of the \
             container."
        )
    ]
    .spacing(16)
    .into()
}
```
