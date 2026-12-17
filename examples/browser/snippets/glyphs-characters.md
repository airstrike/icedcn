```rust
use icedcn::widget::glyphs::{Ramp, Source};
use icedcn::widget::{Glyphs, glyphs};

fn blocks(image: &Source) -> Glyphs<'_> {
    glyphs(image).ramp(Ramp::BLOCKS)
}

fn custom(image: &Source) -> Glyphs<'_> {
    glyphs(image).ramp("  .:-=+*#@")
}
```
