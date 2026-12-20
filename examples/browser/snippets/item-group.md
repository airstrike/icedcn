```rust
use crate::icon;
use icedcn::Fill;
use icedcn::widget::{avatar, button, column, image, item};

fn people() -> [(
    &'static str,
    &'static str,
    &'static image::Handle,
); 3] {
    [
        ("Alex Chen", "alex@example.com", alex_handle()),
        (
            "maxleiter",
            "maxleiter@example.com",
            maxleiter_handle(),
        ),
        (
            "evilrabbit",
            "evilrabbit@example.com",
            evilrabbit_handle(),
        ),
    ]
}

column(people().map(|(name, email, portrait)| {
    item![
        item::media(avatar(portrait).fallback(&name[..1])),
        item::content![item::title(name), item::description(email),].spacing(4),
        item::actions([button(icon::plus())
            .style(button::Ghost)
            .square()
            .rounded()]),
    ]
    .style(item::Outline)
}))
.max_width(384.0)
.width(Fill)
```
