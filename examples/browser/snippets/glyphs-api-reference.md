## API Reference

### `glyphs(source)`

```api
/// Draws a still image or a sequence of frames as characters on a grid of 6 by
/// 10 pixel cells. The image is centered and contained.
glyphs(source: &glyphs::Source) -> Glyphs

/// Sets the width of the grid. The default is `Fill`.
.width(width: impl Into<Length>)

/// Sets the height of the grid. The default is `Fill`.
.height(height: impl Into<Length>)

/// Sets how the image is fitted inside the grid. The default is
/// `ContentFit::Contain`.
.content_fit(fit: impl Into<ContentFit>)

/// Aligns the fitted image on both axes. The default is `Alignment::Center`.
.anchor(anchor: impl Into<Alignment>)

/// Adjusts the exposure, contrast and black point of the image before the
/// characters are chosen. The default is `glyphs::Filter::default()`.
.filter(filter: impl Into<glyphs::Filter>)

/// Sets the characters that brightness is mapped to. The default is
/// `glyphs::Ramp::CLASSIC`.
.ramp(ramp: impl Into<glyphs::Ramp>)

/// Sets a registered font. The default is a 5 by 7 bitmap font, which is also
/// used for glyphs missing from the font.
.font(font: impl Into<Font>)

/// Samples each of the eight dots of a Braille cell on its own. The default is
/// `false`.
.braille(enabled: bool)

/// Sets the ink colors. Three colors make a shadow, midtone and highlight
/// gradient. The default is `glyphs::Palette::Source`.
.palette(palette: impl Into<glyphs::Palette>)

/// Fills whole cells. It takes precedence over `.braille(..)`. The default is
/// `false`.
.solid(solid: bool)

/// Magnifies the image under the pointer. The default is `false`.
.lens(enabled: bool)

/// Moves the image slowly under the grid. The default is `false`.
.drift(enabled: bool)

/// Plays the frames of a sequence when `true` and pauses on the current frame
/// when `false`. The default is `false`.
.playback(enabled: bool)

/// Stops playback, the lens and drift. The default is `false`.
.reduced_motion(reduced: bool)
```

### `glyphs::Source`

```api
/// Creates a still image from tightly packed sRGB RGBA8 pixels.
glyphs::Source::from_rgba(
    size: impl Into<Size<u32>>,
    pixels: impl Into<Vec<u8>>,
) -> Result<glyphs::Source, Error>

/// Allocates a texture for 1 to 120 frames of one size, at most 16 MiB.
glyphs::source::Frames::new(
    size: impl Into<Size<u32>>,
    count: usize,
) -> Result<Frames, Error>

/// Allocates a texture for downsampled frames of size `tile`. The aspect ratio
/// of `size` is preserved.
glyphs::source::Frames::with_samples(
    size: impl Into<Size<u32>>,
    tile: impl Into<Size<u32>>,
    count: usize,
) -> Result<Frames, Error>

/// Appends a frame shown for `delay`. The shortest delay is 10ms.
.push(pixels: impl Into<Vec<u8>>, delay: Duration) -> Result<(), Error>

/// Completes the sequence. `Repeat::Finite(0)` plays it once.
.finish(repeat: Repeat) -> Result<glyphs::Source, Error>
```

### Character sets and fonts

`glyphs::Ramp` provides `CLASSIC`, `MINIMAL`, `STARS`, `BLOCKS` and `BINARY`. A custom string contains 1 to 128 printable ASCII characters, block shades or Braille patterns. A repeated character covers a wider band of brightness. An invalid string is replaced by `CLASSIC`.

Register a font with `.fonts([include_bytes!("GeistMono-Regular.ttf")])` on the application, then set `.font("Geist Mono")` on the grid. Braille dots have the same shape in any font.

### Playback

A sequence holds up to 120 frames or 30 seconds in a texture of at most 2048 by 2048. `Frames::with_samples` preserves the original aspect ratio of downsampled frames.

The lens, drift and playback require GPU rendering. The software renderer draws the first frame.

Try the [standalone example](https://github.com/airstrike/icedcn/tree/master/examples/glyphs) with `cargo run -p glyphs`.

### Image credits

- [Cosmic Cliffs in the Carina Nebula](https://science.nasa.gov/asset/webb/cosmic-cliffs-in-the-carina-nebula-nircam-image/) — NASA, ESA, CSA, STScI (James Webb Space Telescope).
- [Lunar libration and phases](https://commons.wikimedia.org/wiki/File:Lunar_libration_with_phase2.gif) — Tomruen, public domain.
