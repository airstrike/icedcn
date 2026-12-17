```rust
use icedcn::ContentFit;
use icedcn::widget::glyphs::{Filter, Source};
use icedcn::widget::{Glyphs, glyphs};

fn nebula(image: &Source) -> Glyphs<'_> {
    glyphs(image)
        .height(320)
        .content_fit(ContentFit::Cover)
        .filter(Filter {
            exposure: 0.5,
            ..Filter::default()
        })
        .lens(true)
}
```
