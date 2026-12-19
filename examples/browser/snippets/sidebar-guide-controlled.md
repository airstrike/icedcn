## Controlled Sidebar

Store the desktop preference in your application and use the requested value when updating it. The phone sheet keeps a separate temporary open state.

```rust
use icedcn::widget::{row, sidebar};
use icedcn::{Fill, View};

pub fn view<'a>(open: bool) -> View<'a, bool> {
    sidebar::provider(|s| {
        row![
            s.sidebar(sidebar::fixed("Workspace")),
            sidebar::main(sidebar::trigger()),
        ]
        .width(Fill)
        .height(Fill)
    })
    .open(open)
    .on_open_change(|next| next)
    .into()
}
```
