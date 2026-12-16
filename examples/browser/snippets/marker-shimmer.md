```rust
use icedcn::widget::marker::{Separator, shimmer};
use icedcn::widget::{column, marker};

column![
    marker(shimmer("Thinking...")),
    marker(shimmer("Reading 4 files")).style(Separator),
]
.spacing(32)
.max_width(384.0)
.padding([48, 0])
```
