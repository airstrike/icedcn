```rust
use icedcn::widget::scroller::{Item, Scroller, scroller};

pub fn transcript<'a, Message, W>(
    rows: Vec<Item<W>>,
    peek: f32,
) -> Scroller<'a, Message, W> {
    scroller(rows).scroll_margin(24.).previous_item_peek(peek)
}
```

Pass the slider value in logical pixels. The margin adds space above the anchor and the peek keeps the preceding reply in view.
