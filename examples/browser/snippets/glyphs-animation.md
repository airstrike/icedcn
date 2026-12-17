```rust
use std::time::Duration;

use icedcn::widget::glyphs::Source;
use icedcn::widget::glyphs::source::{Error, Frames, Repeat};
use icedcn::widget::{Glyphs, glyphs};

fn cycle(size: [u32; 2], rgba: Vec<Vec<u8>>) -> Result<Source, Error> {
    let mut frames = Frames::new(size, rgba.len())?;
    for pixels in rgba {
        frames.push(pixels, Duration::from_millis(100))?;
    }
    frames.finish(Repeat::Infinite)
}

fn moon(cycle: &Source, playing: bool) -> Glyphs<'_> {
    glyphs(cycle).braille(true).playback(playing)
}
```
