```rust
use icedcn::widget::{menu, menubar};

menubar([
    menubar::menu("File", || {
        menu::group![
            menu::sub![
                "Share",
                menu::item("Email link"),
                menu::item("Messages"),
                menu::item("Notes"),
            ],
            menu::separator(),
            menu::item("Print...").shortcut("⌘P"),
        ]
    }),
    menubar::menu("Edit", || {
        menu::group![
            menu::item("Undo").shortcut("⌘Z"),
            menu::item("Redo").shortcut("⇧⌘Z"),
            menu::separator(),
            menu::sub![
                "Find",
                menu::item("Find..."),
                menu::item("Find Next"),
                menu::item("Find Previous"),
            ],
            menu::separator(),
            menu::item("Cut"),
            menu::item("Copy"),
            menu::item("Paste"),
        ]
    }),
])
.width(288)
```
