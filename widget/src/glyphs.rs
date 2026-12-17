//! Render a still or timed frames as a grid of glyphs.
//!
//! Enable the `glyphs` feature on `icedcn` and import `icedcn::widget::glyphs`.
//! Prepare a [`Source`] once during initialization or update. Borrow it in the view.
//!
//! ```
//! use icedcn_widget::{View, button, glyphs};
//! use icedcn_widget::glyphs::{Ramp, Source};
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     Reset,
//! }
//!
//! fn view(source: &Source) -> View<'_, Message> {
//!     glyphs(source)
//!         .ramp(Ramp::STARS)
//!         .lens(true)
//!         .behind(button("Reset").on_press(Message::Reset))
//!         .into()
//! }
//!
//! let source = Source::from_rgba([2, 1], [20, 40, 60, 255, 250, 200, 100, 255])?;
//! let background = view(&source);
//! # Ok::<(), glyphs::source::Error>(())
//! ```
//!
//! A literal such as `.ramp("  .+*#@")` reserves two dark bands for blank cells.
//! Use 1–128 characters from printable ASCII, `░▒▓█` or Braille (U+2800–U+28FF).
//! Invalid input falls back to [`Ramp::CLASSIC`]. For an editable ramp, check
//! [`Ramp::prepare`] in update to report an error before changing the selection.
//!
//! With [`.braille(true)`](Glyphs::braille), each position in a 2×4 dot grid
//! has its own image sample and brightness threshold. Use a literal such as
//! `.ramp(" ⠁⠟⣿")` to select a whole pattern from a single sample per cell.
//! Both forms use round dots independent of the selected font.
//!
//! The default glyphs are 5×7 bitmaps. To use `.font("Geist Mono")`, register
//! the font in the application with `.fonts([include_bytes!("GeistMono-Regular.ttf").as_slice()])`.
//! Missing glyphs use their bitmap shapes. The foreground font is independent.
//!
//! For animation, append straight sRGB RGBA8 frames to [`source::Frames`],
//! call [`source::Frames::finish`] and set `.playback(true)`. Each pass is
//! limited to 120 frames and 30 seconds, with a minimum delay of 10 ms.
//! Original dimensions may cover up to 4,194,304 pixels per frame. The packed
//! texture must fit in 2048×2048 texels (up to 16 MiB each on CPU and GPU).
//! For smaller samples with the original proportions, use [`source::Frames::with_samples`].
//!
//! The `glyphs` feature enables wgpu. With `vello-cpu` also enabled, software
//! rendering uses a cached still of the first frame (up to 16 MiB), without
//! lens, drift or playback. Foreground controls remain interactive.

mod atlas;
mod braille;
mod motion;
mod pipeline;
pub mod ramp;
pub mod source;

use std::sync::Arc;
#[cfg(debug_assertions)]
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{array, slice};

use iced_core::Length::Fill;
use iced_core::widget::{self, Tree, tree};
use iced_core::window::RedrawRequest;
use iced_core::{
    Alignment, Color, ContentFit, Element, Event, Font, Layout, Length, Point, Rectangle, Shell,
    Size, Vector, Widget,
};
use iced_core::{image, layout, mouse, overlay, renderer};
use iced_renderer::Renderer;
use iced_widget::{Space, space};
use icedcn_core::Theme;

use crate::compose::{Compose, Inherited, View};

use atlas::Atlas;
pub use ramp::Ramp;
pub use source::Source;

#[cfg(debug_assertions)]
static RASTERIZATIONS: AtomicUsize = AtomicUsize::new(0);
#[cfg(debug_assertions)]
static ATLAS_UPLOADS: AtomicUsize = AtomicUsize::new(0);
#[cfg(debug_assertions)]
static BAKES: AtomicUsize = AtomicUsize::new(0);
#[cfg(debug_assertions)]
static SOURCE_UPLOADS: AtomicUsize = AtomicUsize::new(0);
#[cfg(debug_assertions)]
static REDRAWS: AtomicUsize = AtomicUsize::new(0);

/// Process totals for the effect, excluding foreground widgets.
#[cfg(debug_assertions)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Individual font glyphs rasterized.
    pub rasterizations: usize,
    /// Coverage textures uploaded to the GPU.
    pub atlas_uploads: usize,
    /// Sources prepared from pixels, including stills.
    pub bakes: usize,
    /// Packed image textures uploaded to the GPU.
    pub source_uploads: usize,
    /// Redraws requested for lens, drift or playback.
    pub redraws: usize,
}

/// A snapshot of CPU preparation, texture uploads and requests to iced.
#[cfg(debug_assertions)]
pub fn counts() -> Counts {
    Counts {
        rasterizations: RASTERIZATIONS.load(Ordering::Relaxed),
        atlas_uploads: ATLAS_UPLOADS.load(Ordering::Relaxed),
        bakes: BAKES.load(Ordering::Relaxed),
        source_uploads: SOURCE_UPLOADS.load(Ordering::Relaxed),
        redraws: REDRAWS.load(Ordering::Relaxed),
    }
}

/// A fixed-pitch rendering of an immutable image.
#[derive(Debug)]
pub struct Glyphs<'a, W = Space> {
    source: &'a Source,
    ramp: Ramp<'a>,
    font: Option<Font>,
    size: Size<Length>,
    options: Options,
    motion: motion::Settings<'a>,
    content: W,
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
    /// Preserve the sampled color after filtering.
    #[default]
    Source,
    /// Interpolate between shadow, midtone and highlight colors.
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
    braille: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mask {
    Ramp = 0,
    Solid = 1,
    Braille = 2,
}

impl Options {
    fn mask(self) -> Mask {
        if self.solid {
            Mask::Solid
        } else if self.braille {
            Mask::Braille
        } else {
            Mask::Ramp
        }
    }
}

struct State {
    atlas: Arc<Atlas>,
    ramp: Option<(String, Arc<ramp::Prepared>)>,
    still: Option<Still>,
    motion: motion::State,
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
}

/// Draws the image centered and contained, using 6×10 logical cells.
pub fn glyphs(source: &Source) -> Glyphs<'_> {
    Glyphs {
        source,
        ramp: Ramp::CLASSIC,
        font: None,
        size: Size::new(Fill, Fill),
        content: space().width(Fill).height(Fill),
        motion: motion::Settings {
            clip: source.animated().then_some(source),
            ..motion::Settings::default()
        },
        options: Options {
            fit: ContentFit::Contain,
            anchor: Alignment::Center,
            filter: Filter::default(),
            palette: Palette::Source,
            solid: false,
            braille: false,
        },
    }
}

impl<'a> Glyphs<'a> {
    /// Draws the grid under interactive content clipped to the same bounds.
    pub fn behind<W>(self, content: W) -> Glyphs<'a, W> {
        self.map_content(|_| content)
    }
}

impl<'a, W> Glyphs<'a, W> {
    fn map_content<C>(self, f: impl FnOnce(W) -> C) -> Glyphs<'a, C> {
        Glyphs {
            source: self.source,
            ramp: self.ramp,
            font: self.font,
            size: self.size,
            options: self.options,
            motion: self.motion,
            content: f(self.content),
        }
    }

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

    /// Sample each of eight Braille dots independently, with ordered dithering.
    /// Disable to use the configured ramp. [`Self::solid`] takes precedence.
    pub fn braille(mut self, enabled: bool) -> Self {
        self.options.braille = enabled;
        self
    }

    /// Use a registered font for ASCII and block shades, with 5×7 bitmaps for missing glyphs.
    pub fn font(mut self, font: impl Into<Font>) -> Self {
        self.font = Some(font.into());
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

    /// Magnifies the image under the pointer and brightens a narrow ring. Off by default.
    pub fn lens(mut self, enabled: bool) -> Self {
        self.motion.lens = enabled;
        self
    }

    /// Moves the image slowly under the fixed grid, independently of the pointer. Off by default.
    pub fn drift(mut self, enabled: bool) -> Self {
        self.motion.drift = enabled;
        self
    }

    /// Set to `true` to play timed frames. Off by default.
    ///
    /// Set to `false` to pause on the current frame. Resume with the same source
    /// to keep the remaining delay. A different source starts at frame zero.
    pub fn playback(mut self, enabled: bool) -> Self {
        self.motion.playback = enabled;
        self
    }

    /// Freezes playback and disables lens and drift without changing the foreground.
    pub fn reduced_motion(mut self, reduced: bool) -> Self {
        self.motion.reduced = reduced;
        self
    }
}

impl<W> widget::Meta for Glyphs<'_, W> {}

impl<W, Message, Theme> Widget<Message, Theme, Renderer> for Glyphs<'_, W>
where
    W: Widget<Message, Theme, Renderer>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        self.size
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        use iced_core::Renderer as _;

        layout::contained(
            tree,
            limits,
            self.size.width,
            self.size.height,
            |tree, limits| {
                self.content.layout(tree, renderer, &limits.loose());
                tree.size
            },
        );
        let state = tree.state.downcast_mut::<State>();
        let scale = renderer.scale().unwrap_or_default().total();
        if renderer.hardware() {
            state.prepare(self, scale);
            state.motion.select(self.motion);
            state.still = None;
        } else {
            state.motion = motion::State::default();
            state.rasterize(self, tree.size, scale);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if renderer.hardware() {
            let state = tree.state.downcast_mut::<State>();
            let request =
                state
                    .motion
                    .update(self.motion, event, layout.bounds(), cursor, viewport);
            if request != RedrawRequest::Wait {
                #[cfg(debug_assertions)]
                REDRAWS.fetch_add(1, Ordering::Relaxed);
                shell.request_redraw_at(request);
            }
        }

        let (layout, child) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("diff installs one foreground child");
        self.content
            .update(child, event, layout, cursor, renderer, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let (layout, child) = layout
            .iter(&tree.children)
            .next()
            .expect("diff installs one foreground child");
        self.content
            .mouse_interaction(child, layout, cursor, viewport, renderer)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let (layout, child) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("diff installs one foreground child");
        self.content
            .operate(child, layout, viewport, renderer, operation);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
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
            let draw = pipeline::Draw::new(self, ramp, &state.atlas, state.motion.offset);
            renderer.with_layer(clip, |renderer| renderer.draw_primitive(bounds, draw));
        }

        // Quads in the primitive's own layer would appear beneath it.
        let (layout, child) = layout
            .iter(&tree.children)
            .next()
            .expect("diff installs one foreground child");
        renderer.with_layer(clip, |renderer| {
            self.content
                .draw(child, renderer, theme, style, layout, cursor, &clip);
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, Renderer>> {
        let (layout, child) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("diff installs one foreground child");
        self.content
            .overlay(child, layout, renderer, viewport, translation, window)
    }
}

impl<'a, W, Message: 'a> From<Glyphs<'a, W>> for View<'a, Message>
where
    W: Into<View<'a, Message>>,
{
    fn from(widget: Glyphs<'a, W>) -> Self {
        View::new(widget.map_content(Into::into))
    }
}

impl<'a, W, Message: 'a> From<Glyphs<'a, W>> for Element<'a, Message, Theme, Renderer>
where
    W: Into<View<'a, Message>>,
{
    fn from(widget: Glyphs<'a, W>) -> Self {
        widget.map_content(|child| child.into().compose())._boxed()
    }
}

impl<W: Compose<Message>, Message> Compose<Message> for Glyphs<'_, W> {
    fn inherit(&mut self, inherited: &Inherited) {
        self.content.inherit(inherited);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        self.map_content(|child| Box::new(child).compose())._boxed()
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

impl Default for State {
    fn default() -> Self {
        Self {
            atlas: Arc::clone(&atlas::BITMAP),
            ramp: None,
            still: None,
            motion: motion::State::default(),
        }
    }
}

impl State {
    fn prepare<W>(&mut self, widget: &Glyphs<'_, W>, scale: f32) {
        self.resolve(&widget.ramp);
        if !widget.options.braille
            && let Some((_, ramp)) = &self.ramp
        {
            let atlas = Atlas::prepare(widget.font, Grid::cell(scale), ramp);
            if !Arc::ptr_eq(&self.atlas, &atlas) {
                self.atlas = atlas;
                self.still = None;
            }
        }
    }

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

    fn rasterize<W>(&mut self, widget: &Glyphs<'_, W>, size: Size, scale: f32) {
        // A software still occupies at most 16 MiB even on a HiDPI display.
        let scale = scale.min(2048.0 / size.width.max(size.height));
        self.prepare(widget, scale);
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
            let pixels = grid.rasterize(widget.source, options, ramp, &self.atlas);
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
    fn cell(scale: f32) -> Size<u32> {
        Size::new(
            (6.0 * scale).round().max(1.0) as u32,
            (10.0 * scale).round().max(1.0) as u32,
        )
    }

    fn new(source: &Source, options: Options, size: Size, scale: f32) -> Self {
        let pixels = Size::new(
            (size.width * scale).round() as u32,
            (size.height * scale).round() as u32,
        );
        let cell = Self::cell(scale);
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
        Self {
            pixels,
            cell,
            image,
        }
    }

    fn rasterize(
        self,
        source: &Source,
        options: Options,
        ramp: &ramp::Prepared,
        atlas: &Atlas,
    ) -> Vec<u8> {
        let mask = options.mask();
        let dots = braille::dots(self.cell);
        let center = Point::new(self.cell.width as f32 * 0.5, self.cell.height as f32 * 0.5);
        let (offset, size) = if mask == Mask::Solid {
            (Size::default(), self.cell)
        } else {
            atlas.placement(self.cell)
        };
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
                let clip = Size::new(width - left, height - top);
                let sample = |point: Point| {
                    let x = (left as f32 + point.x).min(width as f32 - 0.5);
                    let y = (top as f32 + point.y).min(height as f32 - 0.5);
                    let u = (x - self.image.x) / self.image.width;
                    let v = (y - self.image.y) / self.image.height;
                    let [r, g, b, a] = source.sample(u, v)?;
                    let [r, g, b] = [r, g, b].map(tone);
                    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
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
                    Some((luma, ink.map(|value| (value * 255.0).round() as u8)))
                };
                let mut paint = |x: u32, y: u32, color: [u8; 4], coverage: u8| {
                    let (x, y) = (left + x, top + y);
                    if coverage == 0 {
                        return;
                    }
                    let index = ((y * width + x) * 4) as usize;
                    pixels[index..index + 4].copy_from_slice(&color);
                    pixels[index + 3] =
                        ((u16::from(color[3]) * u16::from(coverage) + 127) / 255) as u8;
                };

                if mask == Mask::Braille {
                    for dot in &dots {
                        if let Some((luma, color)) = sample(dot.center)
                            && luma >= dot.threshold
                        {
                            dot.paint(clip, |x, y, coverage| paint(x, y, color, coverage));
                        }
                    }
                    continue;
                }
                let Some((luma, color)) = sample(center) else {
                    continue;
                };
                let tile = ramp.tile(luma);
                if mask == Mask::Ramp && tile >= 0x2800 {
                    for dot in &dots {
                        if tile & dot.bit != 0 {
                            dot.paint(clip, |x, y, coverage| paint(x, y, color, coverage));
                        }
                    }
                    continue;
                }
                for y in offset.height..(offset.height + size.height).min(clip.height) {
                    for x in offset.width..(offset.width + size.width).min(clip.width) {
                        let coverage = if mask == Mask::Solid {
                            255
                        } else {
                            atlas.sample(
                                tile,
                                Point::new(x - offset.width, y - offset.height),
                                size,
                            )
                        };
                        paint(x, y, color, coverage);
                    }
                }
            }
        }
        pixels
    }
}

#[cfg(test)]
static GEIST_MONO: &[u8] = include_bytes!("../../examples/browser/fonts/GeistMono-Regular.ttf");

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: Size = Size::new(6.0, 10.0);

    fn render(widget: &Glyphs<'_>, size: Size, scale: f32) -> Vec<u8> {
        let grid = Grid::new(widget.source, widget.options, size, scale);
        let ramp = widget.ramp.prepare().unwrap();
        let atlas = Atlas::prepare(widget.font, grid.cell, &ramp);
        grid.rasterize(widget.source, widget.options, &ramp, &atlas)
    }

    #[test]
    fn the_foreground_inherits_disabled_state_and_forwards_one_press() {
        use iced_test::{Simulator, simulator};

        let source = Source::from_rgba([1, 1], [255; 4]).unwrap();
        let _: Element<'_, bool, Theme, Renderer> = glyphs(&source).into();
        let message = String::from("pressed");
        for disabled in [false, true] {
            let child = crate::button(space().width(40).height(40)).on_press(message.as_str());
            let mut view: View<'_, &str> = glyphs(&source)
                .width(64)
                .height(64)
                .lens(true)
                .behind(child)
                .into();
            view.inherit(&Inherited::default().with_disabled(disabled));
            let mut ui = Simulator::new(view.compose());
            ui.point_at(Point::new(10.0, 10.0));
            ui.simulate(simulator::click());
            assert!(ui.drain().eq((!disabled).then_some("pressed")));
        }
    }

    #[test]
    fn fonts_share_geometry_and_preserve_band_order() {
        use iced_core::font::Family;
        use iced_renderer::graphics::text;
        use std::borrow::Cow;

        // View construction in concurrent tests can change the font cache version.
        #[cfg(feature = "symbols")]
        crate::font::load();
        text::font_system()
            .write()
            .unwrap()
            .load_font(Cow::Borrowed(GEIST_MONO));
        let source = Source::from_rgba([1, 1], [255; 4]).unwrap();
        let bitmap = glyphs(&source).ramp("  @");
        let named = glyphs(&source).ramp("  @").font("Geist Mono");
        let family = glyphs(&source).ramp("  @").font(Family::Name("Geist Mono"));
        let font = glyphs(&source).ramp("  @").font(Font::new("Geist Mono"));
        assert_eq!(named.font, family.font);
        assert_eq!(named.font, font.font);
        let mut left = State::default();
        let mut right = State::default();
        left.rasterize(&bitmap, CELL, 2.0);
        right.rasterize(&named, CELL, 2.0);
        let a = left.still.as_ref().unwrap();
        let b = right.still.as_ref().unwrap();
        assert_eq!(a.source, b.source);
        assert_eq!(a.grid, b.grid);
        assert_eq!(left.ramp, right.ramp);
        assert_ne!(left.atlas.key(), right.atlas.key());
        assert_ne!(render(&bitmap, CELL, 2.0), render(&named, CELL, 2.0));

        let old = b.handle.id();
        let atlas = Arc::clone(&right.atlas);
        right.rasterize(&bitmap, CELL, 2.0);
        assert!(Arc::ptr_eq(&left.atlas, &right.atlas));
        assert_ne!(right.still.as_ref().unwrap().handle.id(), old);
        right.rasterize(&named, CELL, 2.0);
        let old = right.still.as_ref().unwrap().handle.id();
        right.rasterize(&family, CELL, 2.0);
        assert_eq!(right.still.as_ref().unwrap().handle.id(), old);
        let mixed = glyphs(&source).ramp(" ⣿@").font("Geist Mono");
        right.rasterize(&mixed, CELL, 2.0);
        assert!(Arc::ptr_eq(&atlas, &right.atlas));
        assert_eq!(render(&mixed, CELL, 2.0), render(&named, CELL, 2.0));
        let revised = font.ramp("@ @").palette([Color::WHITE; 3]).filter(Filter {
            exposure: 0.5,
            ..Filter::default()
        });
        right.rasterize(&revised, CELL, 2.0);
        assert_ne!(right.still.as_ref().unwrap().handle.id(), old);
        assert!(Arc::ptr_eq(&atlas, &right.atlas));
        right.prepare(&revised, 1.0);
        assert_ne!(right.atlas.key(), atlas.key());
        right.prepare(&revised.ramp("@ +"), 2.0);
        assert_ne!(right.atlas.key(), atlas.key());
        right.prepare(&named.font(Font::DEFAULT), 2.0);
        assert_ne!(right.atlas.key(), atlas.key());
        right.prepare(&family, 100.0);
        assert_eq!(right.atlas.size(), Size::new(528, 720));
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
            state.rasterize(&widget, size, scale);
            state.still.as_ref().map(|still| still.handle.id())
        };
        let first = paint(glyphs(&source), CELL, 1.0);
        assert!(first.is_some());
        assert_eq!(
            paint(glyphs(&source).lens(true).drift(true), CELL, 1.0),
            first
        );
        assert_eq!(paint(glyphs(&source.clone()), CELL, 1.0), first);
        let spatial = paint(glyphs(&source).braille(true), CELL, 1.0);
        assert_ne!(first, spatial);
        assert_eq!(
            paint(glyphs(&source).braille(true).font("Geist Mono"), CELL, 1.0),
            spatial
        );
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
    fn braille_matches_unicode_for_each_isolated_sample() {
        let white = [255, 255, 255, 128];
        let flat = Source::from_rgba([1, 1], white).unwrap();
        let marks = ['⠁', '⠈', '⠂', '⠐', '⠄', '⠠', '⡀', '⢀'];
        for (index, mark) in marks.into_iter().enumerate() {
            let mut samples = [[0, 0, 0, 255]; 8];
            samples[index] = white;
            samples[index ^ 1] = [255, 255, 255, 0];
            let image = Source::from_rgba([2, 4], samples.concat()).unwrap();
            let spatial = glyphs(&image).content_fit(ContentFit::Fill).braille(true);
            let literal = glyphs(&flat).ramp(mark.to_string()).font("Geist Mono");
            for scale in [1, 2] {
                let pixels = render(&spatial, CELL, scale as f32);
                assert_eq!(pixels, render(&literal, CELL, scale as f32));
                let x = (index % 2 * 3 * scale) + 3 * scale / 2;
                let y = (2 * (index / 2) + 1) * 10 * scale / 8;
                let start = (y * 6 * scale + x) * 4;
                assert_eq!(&pixels[start..start + 4], white);
                assert!(pixels.chunks_exact(4).all(|p| p[3] <= 128));
            }
        }
    }

    #[test]
    fn spatial_braille_adds_one_dot_per_band_after_filtering() {
        let mut pattern = 0x2800;
        for (level, bit) in [0, 1, 4, 16, 128, 8, 32, 2, 64].into_iter().enumerate() {
            pattern |= bit;
            let gray = (level * 28 + 14) as u8;
            let source = Source::from_rgba([1, 1], [gray, gray, gray, 255]).unwrap();
            let spatial = glyphs(&source).content_fit(ContentFit::Fill).braille(true);
            let literal = glyphs(&source).ramp(char::from_u32(pattern).unwrap().to_string());
            assert_eq!(render(&spatial, CELL, 1.0), render(&literal, CELL, 1.0));
        }
        let source = Source::from_rgba([1, 1], [20, 20, 20, 255]).unwrap();
        let spatial = glyphs(&source).content_fit(ContentFit::Fill).braille(true);
        assert_eq!(render(&spatial, CELL, 1.0), [0; 240]);
        let ink = [Color::from_rgb8(255, 0, 0); 3];
        let brighter = spatial.palette(ink).filter(Filter {
            exposure: 1.0,
            ..Filter::default()
        });
        let literal = glyphs(&source).palette(ink).ramp("⠁");
        assert_eq!(render(&brighter, CELL, 1.0), render(&literal, CELL, 1.0));
    }

    #[test]
    fn braille_clips_partial_cells_and_solid_bypasses_both_masks() {
        let source = Source::from_rgba([1, 1], [255; 4]).unwrap();
        let widget = glyphs(&source).content_fit(ContentFit::Fill).ramp("⣿");
        let size = Size::new(9.0, 13.0);
        let dots = render(&widget, size, 1.0);
        let spatial = widget.braille(true);
        assert_eq!(dots.len(), 9 * 13 * 4);
        assert_eq!(dots, render(&spatial, size, 1.0));
        let solid = spatial.solid(true);
        assert_eq!(render(&solid, size, 1.0), vec![255; dots.len()]);
        assert_eq!(
            render(&solid.braille(false), size, 1.0),
            vec![255; dots.len()]
        );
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
