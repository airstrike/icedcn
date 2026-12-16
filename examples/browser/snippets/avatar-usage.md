## Usage

```rust
use iced::widget::image;
use icedcn::widget::{Avatar, avatar};

fn view(image: image::Handle) -> Avatar<'static> {
    avatar(image).fallback("AT")
}
```

Icon examples import `crate::icon`; follow the shared [icon setup](icedcn://guide/installation#icons) to generate that module and register its font.
