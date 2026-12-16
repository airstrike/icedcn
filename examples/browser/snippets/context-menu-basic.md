```rust
use icedcn::widget::{context_menu, menu};

context_menu(
    |_| area(),
    |_| {
        menu::group![
            menu::item("Back"),
            menu::item("Forward").disabled(true),
            menu::item("Reload"),
        ]
    },
)
```
