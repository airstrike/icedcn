```rust
use icedcn::widget::{context_menu, menu};

context_menu(
    |_| area(),
    move |_| {
        menu::group![
            menu::group![
                menu::label("People"),
                menu::group![
                    menu::item::radio(
                        "Pedro Duarte",
                        "pedro",
                        Some(state.person),
                        Choice::Person,
                    ),
                    menu::item::radio(
                        "Colm Tuite",
                        "colm",
                        Some(state.person),
                        Choice::Person,
                    ),
                ],
            ],
            menu::separator(),
            menu::group![
                menu::label("Theme"),
                menu::group![
                    menu::item::radio(
                        "Light",
                        "light",
                        Some(state.theme),
                        Choice::Theme,
                    ),
                    menu::item::radio(
                        "Dark",
                        "dark",
                        Some(state.theme),
                        Choice::Theme,
                    ),
                    menu::item::radio(
                        "System",
                        "system",
                        Some(state.theme),
                        Choice::Theme,
                    ),
                ],
            ],
        ]
    },
)
```
