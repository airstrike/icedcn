```rust
use icedcn::widget::{context_menu, menu};

context_menu(
    |_| area(),
    |_| {
        menu::group![
            menu::group![
                menu::item("Copy").shortcut("⌘C"),
                menu::item("Cut").shortcut("⌘X"),
            ],
            menu::sub![
                "More Tools",
                menu::group![
                    menu::item("Save Page..."),
                    menu::item("Create Shortcut..."),
                    menu::item("Name Window..."),
                ],
                menu::separator(),
                menu::group![menu::item("Developer Tools")],
                menu::separator(),
                menu::group![menu::item("Delete").style(menu::Destructive)],
            ],
        ]
    },
)
```
