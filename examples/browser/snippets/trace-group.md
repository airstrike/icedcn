```rust
use crate::icon;
use icedcn::widget::trace;

trace![
    line("Searched for rust-version", icon::search),
    line("Read Cargo.toml", icon::file_text),
    line("Ran cargo fetch", icon::terminal),
]
.into()
```
