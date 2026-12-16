```rust
use crate::icon;
use icedcn::widget::marker::Separator;
use icedcn::widget::{column, marker};

column![
    marker("Switched to a new branch").icon(icon::git_branch()),
    marker("Explored 4 files")
        .icon(icon::search())
        .style(Separator),
    marker("Syncing completed")
        .icon(icon::book_open_check())
        .stacked(true),
]
.spacing(48)
.max_width(384.0)
.padding([48, 0])
```
