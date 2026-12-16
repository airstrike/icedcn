```rust
use iced::widget::{Image, image};
use iced::{ContentFit, Fill};
use icedcn::radius;
use icedcn::widget::{AspectRatio, aspect_ratio};

fn preview(photo: image::Handle) -> AspectRatio<Image> {
    let photo = image(photo)
        .width(Fill)
        .height(Fill)
        .content_fit(ContentFit::Cover)
        .border_radius(radius::LG);
    aspect_ratio(photo, 9.0 / 16.0).max_width(160)
}
```
