```rust
use icedcn::View;
use icedcn::widget::{bubble, message, scroller};

pub fn live_reply<'a, Message: Clone + 'a>(
    question: &'a str,
    reply: &'a str,
) -> View<'a, Message> {
    scroller([
        scroller::item(1, message(bubble(question))).anchor(true),
        scroller::item(2, message(bubble(reply).style(bubble::Ghost))),
    ])
    .auto_scroll(true)
    .into()
}
```

Append arriving text to the existing reply in your update handler. Returning to the bottom resumes following.
