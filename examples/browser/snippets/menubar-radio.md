```rust
use icedcn::widget::{menu, menubar};

menubar([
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
                    menu::item::radio("Luis", "luis", Some(user), Choice::User),
                ],
                menu::separator(),
                menu::item("Edit...").inset(true),
                menu::item("Add Profile...").inset(true),
            ]
        }
    }),
    menubar::menu("Theme", {
        let theme = state.theme;
        move || {
            menu::group![menu::group![
                menu::item::radio("Light", "light", Some(theme), Choice::Theme),
                menu::item::radio("Dark", "dark", Some(theme), Choice::Theme),
                menu::item::radio(
                    "System",
                    "system",
                    Some(theme),
                    Choice::Theme,
                ),
            ]]
        }
    }),
])
.width(288)
```
