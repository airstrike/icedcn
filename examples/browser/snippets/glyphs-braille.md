```rust
use icedcn::widget::glyphs::Source;
use icedcn::widget::{Glyphs, glyphs};

fn moon(image: &Source) -> Glyphs<'_> {
    glyphs(image).braille(true)
}
```
