## Usage

Enable the `glyphs` feature on `icedcn`. Prepare a `Source` once during initialization or update, then borrow it in your view.

```rust
use icedcn::widget::glyphs::{Source, source};
use icedcn::widget::{Glyphs, glyphs};

fn load(image: image::RgbaImage) -> Result<Source, source::Error> {
    Source::from_rgba(image.dimensions(), image.into_raw())
}

fn background(image: &Source) -> Glyphs<'_> {
    glyphs(image).lens(true)
}
```

This example uses the `image` crate. For other decoders, pass the dimensions and RGBA bytes directly to `Source::from_rgba`. To place controls over the grid, use iced’s `stack!`.
