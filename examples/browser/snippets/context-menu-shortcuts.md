```rust
use icedcn::widget::{context_menu, menu};

context_menu(
    |_| area(),
    |_| {
        menu::group![
            menu::group![
                menu::item("Back").shortcut("⌘["),
                menu::item("Forward")
                    .disabled(true)
                    .shortcut("⌘]"),
                menu::item("Reload").shortcut("⌘R"),
            ],
            menu::separator(),
            menu::group![
                menu::item("Save").shortcut("⌘S"),
                menu::item("Save As...").shortcut("⇧⌘S"),
            ],
        ]
    },
)
```
