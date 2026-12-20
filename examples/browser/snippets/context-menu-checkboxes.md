```rust
use icedcn::widget::{context_menu, menu};

context_menu(
    |_| area(),
    move |_| {
        menu::group![menu::group![
            menu::item::checkbox("Show Bookmarks Bar", state.checked[0], |v| {
                Choice::Checked(0, v)
            }),
            menu::item::checkbox("Show Full URLs", state.checked[1], |v| {
                Choice::Checked(1, v)
            }),
            menu::item::checkbox(
                "Show Developer Tools",
                state.checked[2],
                |v| Choice::Checked(2, v),
            ),
        ]]
    },
)
```
