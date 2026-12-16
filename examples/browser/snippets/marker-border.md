```rust
use crate::icon;
use icedcn::widget::marker::Border;
use icedcn::widget::{column, marker};

column![
    marker("Switched to release-candidate")
        .icon(icon::git_branch())
        .style(Border),
    marker("Reviewed 8 related files")
        .icon(icon::search())
        .style(Border),
    marker("Opened implementation notes")
        .icon(icon::file_text())
        .style(Border),
]
.spacing(12)
.max_width(384.0)
.padding([48, 0])
```
