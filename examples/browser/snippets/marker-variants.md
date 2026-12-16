```rust
use icedcn::widget::marker::{Border, Separator};
use icedcn::widget::{column, marker};

column![
    marker("A default marker for inline notes."),
    marker("A separator marker").style(Separator),
    marker("A border marker for row boundaries.").style(Border),
]
.spacing(32)
.max_width(384.0)
.padding([48, 0])
```
