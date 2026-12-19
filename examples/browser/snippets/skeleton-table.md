```rust
use icedcn::Fill;
use icedcn::widget::{column, row, skeleton};

column((0..5).map(|_| {
    row![
        skeleton().width(Fill).height(16),
        skeleton().width(96).height(16),
        skeleton().width(80).height(16),
    ]
    .spacing(16)
    .width(Fill)
}))
.spacing(8)
.width(Fill)
.max_width(384.0)
```
