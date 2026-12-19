```rust
use icedcn::widget::{AspectRatio, Image, aspect_ratio, image};
use icedcn::{ContentFit, Fill, radius};

fn preview(photo: image::Handle) -> AspectRatio<Image> {
    let photo = image(photo)
        .width(Fill)
        .height(Fill)
        .content_fit(ContentFit::Cover)
        .border_radius(radius::LG);
    aspect_ratio(photo, 9.0 / 16.0).max_width(160)
}
```
