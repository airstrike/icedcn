```rust
use crate::icon;
use iced::Fill;
use icedcn::View;
use icedcn::widget::input_group::{Align, addon};
use icedcn::widget::{container, input, input_group};

fn demo<'a, Message: Clone + 'a>(size: f32) -> View<'a, Message> {
    container(
        input_group(input("Search...").text_size(size))
            .addon(addon(icon::search().size(16).line_height(1.0)))
            .addon(addon("12 results").align(Align::InlineEnd)),
    )
    .width(Fill)
    .max_width(320.)
    .into()
}
```
