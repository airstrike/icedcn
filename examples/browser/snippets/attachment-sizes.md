```rust
use crate::icon;
use icedcn::widget::{attachment, column, container};
use icedcn::{Fill, Size};

container(
    column![
        attachment("Default attachment")
            .media(icon::file_text().size(16).selectable(false))
            .description("PDF · 2.4 MB"),
        attachment("Small attachment")
            .media(icon::file_text().size(16).selectable(false))
            .description("PDF · 2.4 MB")
            .size(Size::Sm),
        attachment("Extra small attachment")
            .media(icon::file_text().size(14).selectable(false))
            .size(Size::Xs),
    ]
    .spacing(12)
    .width(Fill),
)
.width(Fill)
.max_width(384)
.padding([48, 0])
```
