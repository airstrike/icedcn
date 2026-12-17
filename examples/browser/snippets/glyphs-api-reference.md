## API Reference

Use `glyphs(&source)` for a still image or a sequence of frames. The grid uses 6 × 10 logical pixels per cell.

| Builder | Default | Effect |
| --- | --- | --- |
| `.width()`, `.height()` | `Fill` | Size of the grid. |
| `.content_fit()` | `ContentFit::Contain` | Fit the image inside the grid. |
| `.anchor()` | `Center` | Align the fitted image on both axes. |
| `.filter()` | `Filter::default()` | Adjust brightness and contrast. |
| `.ramp()` | `Ramp::CLASSIC` | Map brightness to characters. |
| `.font()` | 5 × 7 bitmap | Use a registered font. |
| `.braille()` | `false` | Sample each dot in a 2 × 4 grid. |
| `.palette()` | `Palette::Source` | Set three ink colors. |
| `.solid()` | `false` | Fill each cell. |
| `.lens()` | `false` | Magnify the area around the pointer. |
| `.drift()` | `false` | Move the image under the grid. |
| `.playback()` | `false` | Play or pause a sequence. |
| `.reduced_motion()` | `false` | Stop all motion. |

### Character sets and fonts

Choose `CLASSIC`, `MINIMAL`, `STARS`, `BLOCKS`, or `BINARY` from `glyphs::Ramp`. A custom string can contain 1–128 printable ASCII characters, block shades, or Braille patterns. Repeat a character to give it a wider brightness range. Invalid strings fall back to `CLASSIC`.

Register a font with `.fonts([include_bytes!("GeistMono-Regular.ttf")])` on the application, then use `.font("Geist Mono")` on the grid. Braille dots have the same shape with any font.

### Playback

Pass a delay with each frame. You can pack up to 120 frames or 30 seconds in a 2048 × 2048 texture. Use `Frames::with_samples` to preserve the original aspect ratio when you downsample frames.

The lens, drift, and playback require GPU rendering. With the software renderer, the grid displays the first frame.

Try the [standalone example](https://github.com/airstrike/icedcn/tree/master/examples/glyphs) with `cargo run -p glyphs`.

### Image credits

- [Cosmic Cliffs in the Carina Nebula](https://science.nasa.gov/asset/webb/cosmic-cliffs-in-the-carina-nebula-nircam-image/) — NASA, ESA, CSA, STScI (James Webb Space Telescope).
- [Lunar libration and phases](https://commons.wikimedia.org/wiki/File:Lunar_libration_with_phase2.gif) — Tomruen, public domain.
