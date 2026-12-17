```rust
use icedcn::color;
use icedcn::widget::glyphs::Source;
use icedcn::widget::{Glyphs, glyphs};

fn aurora(image: &Source) -> Glyphs<'_> {
    glyphs(image).palette([
        color!(0x312e81),
        color!(0x22d3ee),
        color!(0xfef9c3),
    ])
}
```
