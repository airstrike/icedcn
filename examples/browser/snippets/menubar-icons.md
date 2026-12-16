```rust
use crate::icon;
use icedcn::widget::{menu, menubar};

menubar([
    menubar::menu("File", || {
        menu::group![
            menu::item(with_icon(icon::file(), "New File")).shortcut("⌘N"),
            menu::item(with_icon(icon::folder(), "Open Folder")),
            menu::separator(),
            menu::item(with_icon(icon::save(), "Save")).shortcut("⌘S"),
        ]
    }),
    menubar::menu("More", || {
        menu::group![menu::group![
            menu::item(with_icon(icon::settings(), "Settings")),
            menu::item(with_icon(icon::circle_question_mark(), "Help")),
            menu::separator(),
            menu::item(with_icon(icon::trash(), "Delete"))
                .style(menu::Destructive),
        ]]
    }),
])
.width(288)
```
