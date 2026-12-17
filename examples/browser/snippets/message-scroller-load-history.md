```rust
use icedcn::View;
use icedcn::widget::{bubble, message, scroller};

pub fn archive<'a, Message: Clone + 'a>(
    history: &'a [(u64, &'a str)],
    first: usize,
) -> View<'a, Message> {
    let rows = history
        .iter()
        .skip(first)
        .map(|&(key, body)| scroller::item(key, message(bubble(body))));
    scroller(rows).preserve_scroll_on_prepend(true).into()
}
```

Lower `first` to mount earlier messages. Keep the stored message keys when a new page arrives.
