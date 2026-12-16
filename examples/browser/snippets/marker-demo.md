```rust
use crate::icon;
use icedcn::widget::marker::{Separator, shimmer};
use icedcn::widget::{column, marker, spinner};

column![
    marker("Switched to a new branch").icon(icon::git_branch()),
    marker(shimmer("Thinking...")).icon(spinner().size(16.)),
    marker("Conversation compacted").style(Separator),
    marker("Explored 4 files").icon(icon::search()),
]
.spacing(32)
.max_width(384.0)
.padding([48, 0])
```
