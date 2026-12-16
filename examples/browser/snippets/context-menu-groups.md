```rust
use icedcn::widget::{context_menu, menu};

context_menu(
    |_| area(),
    |_| {
        menu::group![
            menu::group![
                menu::label("File"),
                menu::item("New File").shortcut("⌘N"),
                menu::item("Open File").shortcut("⌘O"),
                menu::item("Save").shortcut("⌘S"),
            ],
            menu::separator(),
            menu::group![
                menu::label("Edit"),
                menu::item("Undo").shortcut("⌘Z"),
                menu::item("Redo").shortcut("⇧⌘Z"),
            ],
            menu::separator(),
            menu::group![
                menu::item("Cut").shortcut("⌘X"),
                menu::item("Copy").shortcut("⌘C"),
                menu::item("Paste").shortcut("⌘V"),
            ],
            menu::separator(),
            menu::group![
                menu::item("Delete")
                    .style(menu::Destructive)
                    .shortcut("⌫")
            ],
        ]
    },
)
```
