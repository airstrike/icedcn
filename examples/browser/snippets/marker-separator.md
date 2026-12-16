```rust
use icedcn::widget::marker::Separator;
use icedcn::widget::{column, marker};

column![
    marker("Today").style(Separator),
    marker("Worked for 42s").style(Separator),
    marker("Conversation compacted").style(Separator),
]
.spacing(32)
.max_width(384.0)
.padding([48, 0])
```
