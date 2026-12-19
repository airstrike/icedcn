```rust
use icedcn::Shrink;
use icedcn::widget::{item, spinner, text};

item![
    item::media(spinner()),
    item::content![item::title("Processing payment...")],
    item::content![text::small("$100.00")].width(Shrink),
]
.style(item::Muted)
```
