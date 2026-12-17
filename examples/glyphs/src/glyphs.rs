//! Sample an image on a fixed grid, with independent tone, ink and coverage.

mod atlas;
mod pipeline;
pub mod ramp;
pub mod source;

use std::array;
use std::sync::Arc;

use iced_core::widget::{self, Tree, tree};
use iced_core::{Alignment, Color, ContentFit, Layout, Length, Rectangle, Size, Widget};
use iced_core::{image, layout, mouse, renderer};
use iced_renderer::Renderer;

pub use ramp::Ramp;
pub use source::Source;

/// A fixed-pitch rendering of an immutable image.
#[derive(Debug)]
pub struct Glyphs<'a> {
    source: &'a Source,
    ramp: Ramp<'a>,
    size: Size<Length>,
    options: Options,
}

/// Tone adjustment in sRGB, applied before measuring brightness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Filter {
    /// Exposure compensation in stops.
    pub exposure: f32,
    /// Power curve. Use values above one for deeper shadows.
    pub contrast: f32,
    /// Normalized black point after exposure.
    pub cutoff: f32,
}

impl Default for Filter {
    fn default() -> Self {
        Self {
            exposure: 0.0,
            contrast: 1.0,
            cutoff: 0.0,
        }
    }
}

/// Ink from the filtered sample or a three-color sRGB gradient.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Palette {
    #[default]
    Source,
    Gradient([Color; 3]),
}

impl From<[Color; 3]> for Palette {
    fn from(colors: [Color; 3]) -> Self {
        Self::Gradient(colors)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Options {
    fit: ContentFit,
    anchor: Alignment,
    filter: Filter,
    palette: Palette,
    solid: bool,
}

#[derive(Default)]
struct State {
    ramp: Option<(String, Arc<ramp::Prepared>)>,
    still: Option<Still>,
}

struct Still {
    source: u64,
    grid: Grid,
    options: Options,
    handle: image::Handle,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Grid {
    pixels: Size<u32>,
    cell: Size<u32>,
    image: Rectangle,
    inset: Size<u32>,
    glyph: Size<u32>,
}

/// Draws the image centered and contained, using 6×10 logical cells.
pub fn glyphs(source: &Source) -> Glyphs<'_> {
    Glyphs {
        source,
        ramp: Ramp::CLASSIC,
        size: Size::new(Length::Fill, Length::Fill),
        options: Options {
            fit: ContentFit::Contain,
            anchor: Alignment::Center,
            filter: Filter::default(),
            palette: Palette::Source,
            solid: false,
        },
    }
}

impl<'a> Glyphs<'a> {
    /// Overrides the fill width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.size.width = width.into();
        self
    }

    /// Overrides the fill height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.size.height = height.into();
        self
    }

    /// Fits the image independently of the glyph grid.
    pub fn content_fit(mut self, fit: impl Into<ContentFit>) -> Self {
        self.options.fit = fit.into();
        self
    }

    /// Aligns the fitted image along both axes.
    pub fn anchor(mut self, anchor: impl Into<Alignment>) -> Self {
        self.options.anchor = anchor.into();
        self
    }

    /// Maps consecutive brightness bands to characters. Defaults to CLASSIC for invalid input.
    pub fn ramp(mut self, ramp: impl Into<Ramp<'a>>) -> Self {
        self.ramp = ramp.into();
        self
    }

    /// Adjusts the sampled image before glyph selection.
    pub fn filter(mut self, filter: impl Into<Filter>) -> Self {
        self.options.filter = filter.into();
        self
    }

    /// Recolors the ink independently of glyph selection.
    pub fn palette(mut self, palette: impl Into<Palette>) -> Self {
        self.options.palette = palette.into();
        self
    }

    /// Fills whole cells for comparison with the masked output.
    pub fn solid(mut self, solid: bool) -> Self {
        self.options.solid = solid;
        self
    }
}

impl widget::Meta for Glyphs<'_> {}

impl<Message, Theme> Widget<Message, Theme, Renderer> for Glyphs<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        self.size
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        use iced_core::Renderer as _;

        tree.size = layout::atomic(limits, self.size.width, self.size.height);
        let state = tree.state.downcast_mut::<State>();
        state.resolve(&self.ramp);
        if renderer.hardware() {
            state.still = None;
        } else {
            let scale = renderer.scale().unwrap_or_default().total();
            state.rasterize(self, tree.size, scale);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced_core::Renderer as _;
        use iced_core::image::Renderer as _;
        use iced_renderer::wgpu::primitive::Renderer as _;

        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let state = tree.state.downcast_ref::<State>();
        if let Some(still) = &state.still {
            renderer.draw_image(
                image::Image::new(&still.handle).filter_method(image::FilterMethod::Nearest),
                bounds,
                clip,
            );
        } else if let Some((_, ramp)) = &state.ramp
            && renderer.hardware()
        {
            renderer.with_layer(clip, |renderer| {
                renderer.draw_primitive(bounds, pipeline::Draw::new(self, ramp));
            });
        }
    }
}

trait Backend {
    fn hardware(&self) -> bool;
}

impl Backend for iced_renderer::wgpu::Renderer {
    fn hardware(&self) -> bool {
        true
    }
}

impl<Software> Backend
    for iced_renderer::fallback::Renderer<iced_renderer::wgpu::Renderer, Software>
{
    fn hardware(&self) -> bool {
        matches!(self, Self::Primary(_))
    }
}

impl State {
    fn resolve(&mut self, ramp: &Ramp<'_>) {
        // No valid symbol occupies more than three UTF-8 bytes.
        let key = if ramp.as_str().len() > ramp::LIMIT * 3 {
            ""
        } else {
            ramp.as_str()
        };
        if self.ramp.as_ref().is_some_and(|(cached, _)| cached == key) {
            return;
        }
        let prepared = ramp.prepare().unwrap_or_else(|_| {
            Ramp::CLASSIC
                .prepare()
                .expect("CLASSIC contains only built-in glyphs")
        });
        self.ramp = Some((key.to_owned(), Arc::new(prepared)));
        self.still = None;
    }

    fn rasterize(&mut self, widget: &Glyphs<'_>, size: Size, scale: f32) {
        // A software still occupies at most 16 MiB even on a HiDPI display.
        let scale = scale.min(2048.0 / size.width.max(size.height));
        let grid = Grid::new(widget.source, widget.options, size, scale);
        if grid.pixels.width == 0 || grid.pixels.height == 0 {
            self.still = None;
            return;
        }
        let source = widget.source.id();
        let options = widget.options;
        if self.still.as_ref().is_some_and(|still| {
            still.source == source && still.options == options && still.grid == grid
        }) {
            return;
        }
        if let Some((_, ramp)) = &self.ramp {
            let pixels = grid.rasterize(widget.source, options, ramp);
            let handle = image::Handle::from_rgba(grid.pixels.width, grid.pixels.height, pixels);
            self.still = Some(Still {
                source,
                grid,
                options,
                handle,
            });
        }
    }
}

impl Filter {
    fn curve(self) -> [f32; 3] {
        [
            self.exposure.clamp(-8.0, 8.0).exp2(),
            self.contrast.clamp(0.01, 8.0),
            self.cutoff.clamp(0.0, 0.999),
        ]
    }
}

impl Palette {
    fn colors(self) -> [[f32; 4]; 3] {
        match self {
            Self::Source => [[0.0; 4]; 3],
            Self::Gradient(colors) => colors.map(|color| [color.r, color.g, color.b, color.a]),
        }
    }
}

impl Grid {
    fn new(source: &Source, options: Options, size: Size, scale: f32) -> Self {
        let pixels = Size::new(
            (size.width * scale).round() as u32,
            (size.height * scale).round() as u32,
        );
        let cell = Size::new(
            (6.0 * scale).round().max(1.0) as u32,
            (10.0 * scale).round().max(1.0) as u32,
        );
        let natural = source.size();
        let fitted = options
            .fit
            .fit((natural.width, natural.height).into(), size);
        let offset = fitted.align(size, options.anchor, options.anchor);
        let image = Rectangle {
            x: offset.x * scale,
            y: offset.y * scale,
            width: fitted.width * scale,
            height: fitted.height * scale,
        };
        let (inset, glyph) = atlas::placement(cell);
        Self {
            pixels,
            cell,
            image,
            inset,
            glyph,
        }
    }

    fn rasterize(self, source: &Source, options: Options, ramp: &ramp::Prepared) -> Vec<u8> {
        let [gain, power, black] = options.filter.curve();
        let tone = |value: f32| {
            ((value * gain - black) / (1.0 - black))
                .clamp(0.0, 1.0)
                .powf(power)
        };
        let [dark, middle, light] = options.palette.colors();
        let Size { width, height } = self.pixels;
        let mut pixels = vec![0; (width * height * 4) as usize];
        let rows = (0..height).step_by(self.cell.height as usize);
        for top in rows {
            let columns = (0..width).step_by(self.cell.width as usize);
            for left in columns {
                let center = |start: u32, pitch: u32, end: u32| {
                    (start as f32 + pitch as f32 * 0.5).min(end as f32 - 0.5)
                };
                let u = (center(left, self.cell.width, width) - self.image.x) / self.image.width;
                let v = (center(top, self.cell.height, height) - self.image.y) / self.image.height;
                let Some([r, g, b, a]) = source.sample(u, v) else {
                    continue;
                };
                let [r, g, b] = [r, g, b].map(tone);
                let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let tile = ramp.tile(luma);
                let mut ink = match options.palette {
                    Palette::Source => [r, g, b, 1.0],
                    Palette::Gradient(_) => {
                        let (low, high, t) = if luma < 0.5 {
                            (dark, middle, luma * 2.0)
                        } else {
                            (middle, light, luma * 2.0 - 1.0)
                        };
                        array::from_fn(|i| low[i] * (1.0 - t) + high[i] * t)
                    }
                };
                ink[3] *= a;
                let color = ink.map(|value| (value * 255.0).round() as u8);
                let (offset, size) = if options.solid {
                    (Size::default(), self.cell)
                } else {
                    (self.inset, self.glyph)
                };
                let x0 = left + offset.width;
                let y0 = top + offset.height;
                let texel = |position, length, extent| (2 * position + 1) * extent / (2 * length);
                for y in y0..(y0 + size.height).min(height) {
                    for x in x0..(x0 + size.width).min(width) {
                        let coverage = if options.solid {
                            255
                        } else {
                            atlas::coverage(
                                tile,
                                texel(x - x0, size.width, atlas::TILE.width),
                                texel(y - y0, size.height, atlas::TILE.height),
                            )
                        };
                        if coverage == 0 {
                            continue;
                        }
                        let index = ((y * width + x) * 4) as usize;
                        pixels[index..index + 4].copy_from_slice(&color);
                        pixels[index + 3] =
                            ((u16::from(color[3]) * u16::from(coverage) + 127) / 255) as u8;
                    }
                }
            }
        }
        pixels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: Size = Size::new(6.0, 10.0);

    fn render(widget: &Glyphs<'_>, size: Size, scale: f32) -> Vec<u8> {
        let grid = Grid::new(widget.source, widget.options, size, scale);
        grid.rasterize(
            widget.source,
            widget.options,
            &widget.ramp.prepare().unwrap(),
        )
    }

    #[test]
    fn all_ramp_inputs_share_the_same_prepared_tiles() {
        let source = Source::from_rgba([1, 1], [255; 4]).unwrap();
        let characters = " ..+*".to_owned();
        let examples = [
            glyphs(&source).ramp(Ramp::STARS),
            glyphs(&source).ramp(" ..+*"),
            glyphs(&source).ramp(&characters),
            glyphs(&source).ramp(characters.clone()),
        ];
        let mut state = State::default();
        state.resolve(&examples[0].ramp);
        let first = Arc::clone(&state.ramp.as_ref().unwrap().1);
        let expected = render(&examples[0], CELL, 1.0);
        for widget in examples {
            state.resolve(&widget.ramp);
            assert!(Arc::ptr_eq(&first, &state.ramp.as_ref().unwrap().1));
            assert_eq!(render(&widget, CELL, 1.0), expected);
        }
        for invalid in ["", "\n", "☀", &"*".repeat(129), &"x".repeat(4096)] {
            state.resolve(&Ramp::from(invalid));
            assert_eq!(
                *state.ramp.as_ref().unwrap().1,
                Ramp::CLASSIC.prepare().unwrap()
            );
        }
    }

    #[test]
    fn still_changes_only_with_source_geometry_or_appearance() {
        let source = Source::from_rgba([1, 1], [255; 4]).unwrap();
        let mut state = State::default();
        let mut paint = |widget: Glyphs<'_>, size, scale| {
            state.resolve(&widget.ramp);
            state.rasterize(&widget, size, scale);
            state.still.as_ref().map(|still| still.handle.id())
        };
        let first = paint(glyphs(&source), CELL, 1.0);
        assert!(first.is_some());
        assert_eq!(paint(glyphs(&source.clone()), CELL, 1.0), first);
        let changed = paint(glyphs(&source).ramp("*"), CELL, 1.0);
        assert_ne!(first, changed);
        assert_eq!(paint(glyphs(&source).ramp("*"), CELL, 1.0), changed);
        let solid = paint(glyphs(&source).ramp("*").solid(true), CELL, 1.0);
        assert_ne!(changed, solid);
        let scaled = paint(glyphs(&source).ramp("*").solid(true), CELL, 2.0);
        assert_ne!(scaled, solid);
        let other = Source::from_rgba([1, 1], [0; 4]).unwrap();
        assert_ne!(
            paint(glyphs(&other).ramp("*").solid(true), CELL, 2.0),
            scaled
        );
        assert_eq!(paint(glyphs(&source), Size::ZERO, 1.0), None);
    }

    #[test]
    fn blank_highlight_and_alpha_are_independent() {
        let source = Source::from_rgba([2, 1], [0, 0, 0, 255, 255, 255, 255, 128]).unwrap();
        let widget = glyphs(&source).ramp(" █").content_fit(ContentFit::Fill);
        for scale in [1, 2] {
            let pixels = render(&widget, Size::new(12.0, 10.0), scale as f32);
            let mut lit = 0;
            for (i, pixel) in pixels.chunks_exact(4).enumerate() {
                if pixel[3] > 0 {
                    assert!(i % (12 * scale) >= 6 * scale);
                    assert_eq!(pixel, [255, 255, 255, 128]);
                    lit += 1;
                }
            }
            assert_eq!(lit, 35 * scale * scale);
        }
        let blank = Source::from_rgba([1, 1], [255, 255, 255, 0]).unwrap();
        let pixels = render(&glyphs(&blank).ramp("█").solid(true), CELL, 1.0);
        assert!(pixels.iter().all(|&v| v == 0));
    }

    #[test]
    fn cover_keeps_the_requested_edge_and_contain_keeps_padding() {
        let source = Source::from_rgba([2, 1], [255, 0, 0, 255, 0, 0, 255, 255]).unwrap();
        let view = glyphs(&source)
            .content_fit(ContentFit::Cover)
            .anchor(Alignment::End)
            .solid(true);
        assert_eq!(render(&view, CELL, 1.0), [0, 0, 255, 255].repeat(60));
        let tall = render(&glyphs(&source).solid(true), Size::new(6.0, 30.0), 1.0);
        assert_eq!(&tall[..240], &[0; 240]);
        assert_eq!(&tall[240..244], &[128, 0, 128, 255]);
        assert_eq!(&tall[480..], &[0; 240]);
    }

    #[test]
    fn tone_precedes_selection_and_palette_only_changes_ink() {
        let source = Source::from_rgba([1, 1], [96, 96, 96, 255]).unwrap();
        let widget = glyphs(&source).ramp(" █");
        assert_eq!(render(&widget, CELL, 1.0), [0; 240]);
        let brighter = widget.filter(Filter {
            exposure: 1.0,
            ..Filter::default()
        });
        let gray = render(&brighter, CELL, 1.0);
        let red = render(
            &brighter.palette([Color::from_rgb8(255, 0, 0); 3]),
            CELL,
            1.0,
        );
        assert_eq!(&gray[24..28], &[192, 192, 192, 255]);
        assert_eq!(&red[24..28], &[255, 0, 0, 255]);
        assert!(
            gray.iter()
                .skip(3)
                .step_by(4)
                .eq(red.iter().skip(3).step_by(4))
        );
    }
}
