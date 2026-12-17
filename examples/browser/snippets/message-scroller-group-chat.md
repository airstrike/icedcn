```rust
use icedcn::View;
use icedcn::widget::{bubble, marker, message, scroller};
use scroller::Item;

pub fn add_rocky<'a, Message: Clone + 'a>(
    history: impl IntoIterator<Item = Item<View<'a, Message>>>,
    joined_key: u64,
    reply_key: u64,
    body: &'a str,
) -> View<'a, Message> {
    let joined = marker("Rocky has joined the chat").style(marker::Separator);
    let reply = message(bubble(body).style(bubble::Tinted)).header("Rocky");
    scroller(history.into_iter().chain([
        scroller::item(joined_key, joined.into()).anchor(true),
        scroller::item(reply_key, reply.into()),
    ]))
    .into()
}
```
