```rust
use icedcn::Fill;
use icedcn::widget::{column, skeleton};

column![
    column![
        skeleton().width(80).height(16),
        skeleton().width(Fill).height(32)
    ]
    .spacing(12)
    .width(Fill),
    column![
        skeleton().width(96).height(16),
        skeleton().width(Fill).height(32)
    ]
    .spacing(12)
    .width(Fill),
    skeleton().width(96).height(32),
]
.spacing(28)
.width(Fill)
.max_width(320.0)
```
