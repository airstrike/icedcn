## Usage

A provider connects the trigger to the panel and stores its open state. This example sends the selected destination to the application.

```rust
use icedcn::widget::{row, sidebar};
use icedcn::{Fill, View};

pub fn view<'a>() -> View<'a, &'static str> {
    sidebar::provider(|s| {
        let links = ["Dashboard", "Settings"]
            .map(|name| sidebar::menu::button(name).on_press(name));
        row![
            s.sidebar(sidebar::fixed(sidebar::menu(links))),
            sidebar::main(sidebar::trigger()),
        ]
        .width(Fill)
        .height(Fill)
    })
    .into()
}
```
