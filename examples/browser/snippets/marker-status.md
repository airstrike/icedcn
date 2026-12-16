```rust
use icedcn::widget::marker::Separator;
use icedcn::widget::{column, marker, spinner};

column![
    marker("Compacting conversation").icon(spinner().size(16.)),
    marker("Running tests")
        .icon(spinner().size(16.))
        .style(Separator),
]
.spacing(32)
.max_width(384.0)
.padding([48, 0])
```
