```rust
use icedcn::widget::{menu, menubar};

menubar([
    menubar::menu("File", || {
        menu::group![
            menu::group![
                menu::item("New Tab").shortcut("⌘T"),
                menu::item("New Window").shortcut("⌘N"),
                menu::item("New Incognito Window").disabled(true),
            ],
            menu::separator(),
            menu::group![menu::sub![
                "Share",
                menu::group![
                    menu::item("Email link"),
                    menu::item("Messages"),
                    menu::item("Notes"),
                ]
            ]],
            menu::separator(),
            menu::group![menu::item("Print...").shortcut("⌘P")],
        ]
    }),
    menubar::menu("Edit", || {
        menu::group![
            menu::group![
                menu::item("Undo").shortcut("⌘Z"),
                menu::item("Redo").shortcut("⇧⌘Z"),
            ],
            menu::separator(),
            menu::group![menu::sub![
                "Find",
                menu::group![menu::item("Search the web")],
                menu::separator(),
                menu::group![
                    menu::item("Find..."),
                    menu::item("Find Next"),
                    menu::item("Find Previous"),
                ],
            ]],
            menu::separator(),
            menu::group![
                menu::item("Cut"),
                menu::item("Copy"),
                menu::item("Paste"),
            ],
        ]
    }),
    menubar::menu("View", {
        let bookmarks_bar = state.checked.contains(&"Bookmarks Bar");
        let full_urls = state.checked.contains(&"Full URLs");
        move || {
            menu::group![
                menu::group![
                    menu::item::checkbox("Bookmarks Bar", bookmarks_bar, |v| {
                        Choice::Check("Bookmarks Bar", v)
                    }),
                    menu::item::checkbox("Full URLs", full_urls, |v| {
                        Choice::Check("Full URLs", v)
                    }),
                ],
                menu::separator(),
                menu::group![
                    menu::item("Reload").shortcut("⌘R").inset(true),
                    menu::item("Force Reload")
                        .disabled(true)
                        .shortcut("⇧⌘R")
                        .inset(true),
                ],
                menu::separator(),
                menu::group![menu::item("Toggle Fullscreen").inset(true)],
                menu::separator(),
                menu::group![menu::item("Hide Sidebar").inset(true)],
            ]
        }
    })
    .width(176),
    menubar::menu("Profiles", {
        let user = state.user;
        move || {
            menu::group![
                menu::group![
                    menu::item::radio("Andy", "andy", Some(user), Choice::User),
                    menu::item::radio(
                        "Benoit",
                        "benoit",
                        Some(user),
                        Choice::User,
                    ),
                    menu::item::radio("Luis", "Luis", Some(user), Choice::User),
                ],
                menu::separator(),
                menu::group![menu::item("Edit...").inset(true)],
                menu::separator(),
                menu::group![menu::item("Add Profile...").inset(true)],
            ]
        }
    }),
])
.width(288)
```
