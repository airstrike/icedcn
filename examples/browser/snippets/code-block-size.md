```rust
use crate::icon;
use icedcn::widget::{code_block, column};
use icedcn::{Fill, Size};

column![
    code_block(code_block::content(OUTPUT).wrap(true)).header(
        code_block::header(
            code_block::title("Terminal").icon(icon::terminal())
        )
        .actions(code_block::copy_button(OUTPUT))
    ),
    code_block(code_block::content(OUTPUT).wrap(true))
        .header(
            code_block::header(
                code_block::title("Terminal").icon(icon::terminal())
            )
            .actions(code_block::copy_button(OUTPUT))
        )
        .size(Size::Sm),
]
.width(Fill)
.spacing(16)

const OUTPUT: &str = r##"$ cargo check -p notebook
    Checking notebook v0.1.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s"##;
```
