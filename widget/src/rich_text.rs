//! Theme-aware rich-text widget.
//!
//! Build inline runs of differently-styled text without resorting to a
//! `row![text, text]` hack. Each [`Span`] carries an optional theme-aware
//! color [`Token`] that is resolved against the active palette at draw time
//! — so the same widget renders correctly in light and dark modes without
//! the user ever touching a concrete `Color`.
//!
//! # Example
//!
//! ```ignore
//! use icedcn::rich_text;
//! use icedcn::widget::{rich_text::span, text};
//! use icedcn::theme::Token;
//!
//! rich_text![
//!     span("Required Field ").size(text::size::SM).medium(),
//!     span("*").size(text::size::SM).color(Token::Destructive),
//! ]
//! ```
//!
//! # Implementation
//!
//! iced 0.15's stock `iced_widget::text::Rich` takes per-span concrete
//! `Color` at construction time. Per-span theme-resolved colors require
//! reaching `&Theme` after the spans were built, which the stock widget
//! doesn't expose. We vendor the minimal `Rich::layout` / `Rich::draw`
//! algorithm here and resolve `Token` → `Color` at draw time, rebuilding
//! the cached paragraph when the palette changes.

mod decoration;
#[cfg(feature = "markdown")]
mod prose;
#[cfg(feature = "markdown")]
pub use prose::markdown;

use crate::text::leading;
use std::cell::RefCell;
use std::ops::{Add, Range};

use crate::core::alignment;
use crate::core::font;
use crate::core::layout;
use crate::core::mouse::{self, Button};
use crate::core::renderer;
use crate::core::text;
use crate::core::text::mark;
use crate::core::text::paragraph::Paragraph as _;
use crate::core::widget::text::{Alignment, Catalog, Shaping, Wrapping};
use crate::core::widget::tree::{self, Tree};
use crate::core::widget::{Meta, Operation, operation};
use crate::core::{
    Border, Color, Element, Em, Event, Font, Layout, Length, Padding, Pixels, Point, Rectangle,
    Shell, Size, Text, Widget,
};
use iced_widget::Renderer;
use icedcn_core::Theme;
use icedcn_core::theme::Token;

use crate::compose::{Compose, Inherited, View};

/// Local alias for iced's text fragment so callers don't have to type
/// the iced-core path inline.
type Fragment<'a> = text::Fragment<'a>;

/// One inline run of text inside a [`RichText`].
///
/// Spans can combine a theme color with inline decoration. Underlines
/// skip descending strokes by default, as in CSS.
#[derive(Debug, Clone)]
pub struct Span<'a> {
    run: text::Span<'a, String>,
    weight: Option<font::Weight>,
    italic: bool,
    paint: Paint,
}

/// Create a [`Span`] with the given text fragment.
pub fn span<'a>(fragment: impl text::IntoFragment<'a>) -> Span<'a> {
    Span::new(text::Span::new(fragment))
}

impl<'a> Span<'a> {
    fn new(run: text::Span<'a, String>) -> Self {
        Self {
            run,
            weight: None,
            italic: false,
            paint: Paint {
                color: None,
                background: None,
                skip_ink: true,
                underline_opacity: 1.0,
            },
        }
    }

    /// Set the font size of this span.
    pub fn size(mut self, size: impl Into<crate::Size>) -> Self {
        self.run.size = Some(Pixels(size.into().text_size()));
        self
    }

    /// Override the font for this run, for example for inline code.
    pub fn font(mut self, font: impl Into<iced_core::Font>) -> Self {
        self.run.font = Some(font.into());
        self
    }

    /// Set the font weight of this span.
    pub fn weight(mut self, weight: impl Into<crate::Weight>) -> Self {
        self.weight = Some(weight.into().into());
        self
    }

    /// Shorthand for [`Self::weight`] with [`Weight::Medium`].
    pub fn medium(self) -> Self {
        self.weight(crate::Weight::Medium)
    }

    /// Shorthand for [`Self::weight`] with [`Weight::Semibold`].
    pub fn semibold(self) -> Self {
        self.weight(crate::Weight::Semibold)
    }

    /// Shorthand for [`Self::weight`] with [`Weight::Bold`].
    pub fn bold(self) -> Self {
        self.weight(crate::Weight::Bold)
    }

    /// Render this span in italic.
    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// Override the line height of this span.
    pub fn line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
        self.run.line_height = Some(line_height.into());
        self
    }

    /// Override the letter spacing of this span.
    pub fn letter_spacing(mut self, letter_spacing: impl Into<Em>) -> Self {
        self.run.letter_spacing = Some(letter_spacing.into());
        self
    }

    /// Set native span padding. Horizontal padding participates in shaping;
    /// vertical padding extends the highlight above and below the line box.
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.run.padding = padding.into();
        self
    }

    /// Paint a theme-aware background behind this span's wrapped regions.
    pub fn background(mut self, background: impl Into<Token>) -> Self {
        self.paint.background = Some(background.into());
        self
    }

    /// Set the native border of the span highlight.
    pub fn border(mut self, border: impl Into<Border>) -> Self {
        self.run = self.run.border(border);
        self
    }

    /// Draw an underline in the span's text color.
    pub fn underline(mut self, enabled: bool) -> Self {
        self.run.underline = enabled;
        self
    }

    /// Break the underline around intersecting ink (the default).
    /// Use `false` for a continuous line. This does not enable the underline.
    ///
    /// ```
    /// use icedcn_widget::{rich_text, span};
    ///
    /// rich_text([
    ///     span("guide").underline(true),
    ///     span("guide").underline(true).skip_ink(false),
    /// ]);
    /// ```
    pub fn skip_ink(mut self, enabled: bool) -> Self {
        self.paint.skip_ink = enabled;
        self
    }

    /// Set the underline opacity. Hovered links use the full text color.
    pub fn underline_opacity(mut self, opacity: f32) -> Self {
        self.paint.underline_opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// Apply a theme-aware color to this span.
    ///
    /// Resolves against the active palette at draw time, so the same
    /// span renders correctly in both light and dark modes.
    pub fn color(mut self, color: impl Into<Token>) -> Self {
        let color = color.into();
        self.paint.color = Some((color, color));
        self
    }

    /// Use different span colors for light and dark themes.
    pub fn color_pair(mut self, light: impl Into<Token>, dark: impl Into<Token>) -> Self {
        self.paint.color = Some((light.into(), dark.into()));
        self
    }

    /// Set the size iff this span has none.
    fn fallback_size(mut self, size: f32) -> Self {
        if self.run.size.is_none() {
            self.run.size = Some(Pixels(size));
        }
        self
    }

    /// Set the weight iff this span has none.
    fn fallback_weight(mut self, weight: font::Weight) -> Self {
        if self.weight.is_none() {
            self.weight = Some(weight);
        }
        self
    }

    fn into_run(self, default_font: Font) -> (Run, Paint) {
        let mut run = self.run.to_static();
        if self.italic {
            run.font = Some(run.font.unwrap_or(default_font).style(font::Style::Italic));
        }
        if let Some(weight) = self.weight {
            run.font = Some(run.font.unwrap_or(default_font).weight(weight));
        }
        (run, self.paint)
    }
}

// `&str` / `String` ergonomics: `rich_text![span("..."), "literal"]` works.
impl<'a> From<&'a str> for Span<'a> {
    fn from(s: &'a str) -> Self {
        span(s)
    }
}

impl From<String> for Span<'_> {
    fn from(s: String) -> Self {
        span(s)
    }
}

// Compose with a `Token` via `+` — `span("hi") + Token::Destructive`.
impl<'a> Add<Token> for Span<'a> {
    type Output = Span<'a>;
    fn add(self, rhs: Token) -> Span<'a> {
        self.color(rhs)
    }
}

/// A bunch of inline [`Span`]s rendered as a single text widget.
///
/// Theme-aware: each span's [`Token`] color is resolved against the active
/// palette at draw time, so swapping themes re-colors spans correctly.
pub struct RichText<'a, S = Vec<Span<'a>>> {
    font: Option<iced_core::Font>,
    spans: S,
    size: Option<Pixels>,
    line_height: Option<text::LineHeight>,
    /// The leading of the `text-*` step or the cascade; `line_height` wins.
    leading: Option<text::LineHeight>,
    width: Length,
    height: Length,
    align_x: Alignment,
    align_y: alignment::Vertical,
    selectable: Option<bool>,
    wrapping: Wrapping,
    letter_spacing: Em,
    /// Default color applied to spans that lack their own `color`. Driven
    /// by the catalog (so call sites can `style(theme::text::Foreground)`
    /// to set a baseline) — but most sites don't need it.
    class: <Theme as Catalog>::Class<'a>,
}

/// Create a [`RichText`] from an iterator of spans.
pub fn rich_text<'a>(spans: impl IntoIterator<Item = Span<'a>>) -> RichText<'a> {
    RichText::new(spans.into_iter().collect())
}

impl<'a, S> RichText<'a, S> {
    fn new(spans: S) -> Self {
        Self {
            font: None,
            spans,
            size: None,
            line_height: None,
            leading: None,
            width: Length::Shrink,
            height: Length::Shrink,
            align_x: Alignment::Default,
            align_y: alignment::Vertical::Top,
            selectable: None,
            wrapping: Wrapping::default(),
            letter_spacing: Em::default(),
            class: <Theme as Catalog>::default(),
        }
    }

    fn format<R: text::Renderer>(&self, renderer: &R, bounds: Size) -> Text<()> {
        Text {
            content: (),
            bounds,
            size: self.size.unwrap_or_else(|| renderer.text_size()),
            font: self.font.unwrap_or_else(|| text::Renderer::font(renderer)),
            line_height: self.line_height.or(self.leading).unwrap_or(leading::NORMAL),
            align_x: self.align_x,
            align_y: self.align_y,
            shaping: Shaping::Advanced,
            wrapping: self.wrapping,
            ellipsis: text::Ellipsis::default(),
            letter_spacing: self.letter_spacing,
            font_features: Vec::new(),
            font_variations: Vec::new(),
            weight: None,
            hint_factor: renderer.hint_factor(),
        }
    }

    /// Set the base font used to shape and draw this paragraph.
    pub fn font(mut self, font: impl Into<iced_core::Font>) -> Self {
        self.font = Some(font.into());
        self
    }

    /// Set the default font size of the rich text. Spans may override
    /// per-span. A `text-*` step also sets its leading, like
    /// [`Text::size`](crate::text::Text).
    pub fn size(mut self, size: impl Into<crate::Size>) -> Self {
        let size = size.into();
        self.size = Some(Pixels(size.text_size()));
        self.leading = size.leading().map(text::LineHeight::Relative);
        self
    }

    /// Set the line height.
    pub fn line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
        self.line_height = Some(line_height.into());
        self
    }

    /// Set the width of the layout box.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Set the height of the layout box.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Set the horizontal alignment.
    pub fn align_x(mut self, alignment: impl Into<Alignment>) -> Self {
        self.align_x = alignment.into();
        self
    }

    /// Set the vertical alignment.
    pub fn align_y(mut self, alignment: impl Into<alignment::Vertical>) -> Self {
        self.align_y = alignment.into();
        self
    }

    /// Allow native text selection. Defaults to true outside button labels.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = Some(selectable);
        self
    }

    /// Set the wrapping strategy.
    pub fn wrapping(mut self, wrapping: Wrapping) -> Self {
        self.wrapping = wrapping;
        self
    }

    /// Set the letter spacing.
    pub fn letter_spacing(mut self, letter_spacing: impl Into<Em>) -> Self {
        self.letter_spacing = letter_spacing.into();
        self
    }

    /// Set the catalog class for the default span color (analogous to
    /// iced's `Rich::style`).
    pub fn style(mut self, style: impl Into<iced_widget::text::StyleFn<'a, Theme>>) -> Self {
        self.class = style.into();
        self
    }
}

type Run = text::Span<'static, String>;

#[derive(Debug, PartialEq, Clone, Copy)]
struct Paint {
    color: Option<(Token, Token)>,
    background: Option<Token>,
    skip_ink: bool,
    underline_opacity: f32,
}

#[derive(Default)]
struct Runs {
    spans: Vec<Run>,
    paint: Vec<Paint>,
    #[cfg(feature = "markdown")]
    source: Option<prose::Source>,
}

impl Paint {
    fn color(self, theme: &Theme) -> Option<Color> {
        self.color.map(|(light, dark)| {
            let token = if theme.neutral.is_dark { dark } else { light };
            token.resolve(theme).into()
        })
    }
}

impl Runs {
    fn collect<'a>(spans: impl Iterator<Item = Span<'a>>, font: Font) -> Self {
        let (spans, paint) = spans.map(|span| span.into_run(font)).unzip();
        Self {
            spans,
            paint,
            #[cfg(feature = "markdown")]
            source: None,
        }
    }
}

trait Content<Message> {
    fn prepare(&self, font: Font, runs: &mut Runs) -> bool;
    fn click(&self, _url: &str) -> Option<Message> {
        None
    }
}

impl<Message> Content<Message> for Vec<Span<'_>> {
    fn prepare(&self, font: Font, runs: &mut Runs) -> bool {
        let next = Runs::collect(self.iter().cloned(), font);
        // iced's Span equality compares the shaping attributes only.
        let changed = runs.paint != next.paint
            || runs.spans.len() != next.spans.len()
            || runs.spans.iter().zip(&next.spans).any(|(a, b)| {
                a != b
                    || a.padding != b.padding
                    || a.highlight != b.highlight
                    || a.underline != b.underline
                    || a.strikethrough != b.strikethrough
                    || a.link != b.link
            });
        if changed {
            *runs = next;
        }
        changed
    }
}

// Selection belongs to the laid-out paragraph. The renderer retains a weak
// reference to the colored paragraph, so keep its owner through presentation.
#[derive(Default)]
struct State<P: text::Paragraph> {
    runs: Runs,
    paragraph: P,
    colored: RefCell<Option<(Vec<Option<Color>>, P)>>,
    decorations: decoration::Layout,
    hovered: Option<usize>,
    pressed: Option<usize>,
}

struct Operand<'a, P: text::Paragraph> {
    state: &'a mut State<P>,
    anchor: Point,
    selectable: bool,
}

impl<P: text::Paragraph> operation::Text for Operand<'_, P> {
    fn text(&self) -> Fragment<'_> {
        self.state
            .runs
            .spans
            .iter()
            .map(|span| span.text.as_ref())
            .collect::<String>()
            .into()
    }

    fn select(&mut self, start: Point, end: Point, target: text::Target) {
        if self.selectable {
            let offset = self.anchor - Point::ORIGIN;
            self.state
                .paragraph
                .select(start - offset, end - offset, target);
        }
    }

    fn select_all(&mut self) {
        if self.selectable {
            self.state.paragraph.select_all();
        }
    }

    fn deselect(&mut self) {
        self.state.paragraph.deselect();
    }

    fn copy(&mut self) -> Option<String> {
        if self.selectable {
            self.state.paragraph.copy()
        } else {
            None
        }
    }

    fn mark(&mut self, ranges: &[Range<usize>], active: Option<usize>) -> Option<Rectangle> {
        self.state.paragraph.mark(ranges, active);

        mark::active(self.state.paragraph.marks())
            .map(|bounds| bounds + (self.anchor - Point::ORIGIN))
    }

    fn select_range(&mut self, range: Range<usize>) {
        if self.selectable {
            self.state.paragraph.select_range(range);
        }
    }
}

impl<S> Meta for RichText<'_, S> {}

// Generic over the renderer, as iced's text widgets are, so the paragraph is
// the renderer's own type rather than a concrete one fixed by features.
impl<'a, Message: 'a, R: text::Renderer, S: Content<Message>> Widget<Message, Theme, R>
    for RichText<'a, S>
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<R::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<R::Paragraph>::default())
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &R, limits: &layout::Limits) {
        let state = tree.state.downcast_mut::<State<R::Paragraph>>();
        let font = self.font.unwrap_or_else(|| text::Renderer::font(renderer));
        let changed = self.spans.prepare(font, &mut state.runs);
        tree.size = layout::sized(limits, self.width, self.height, |limits| {
            let format = self.format(renderer, limits.bounds());
            let difference = if changed {
                state.pressed = None;
                text::Difference::Shape
            } else {
                state.paragraph.compare(format.clone())
            };
            match difference {
                text::Difference::None => return state.paragraph.min_bounds(),
                text::Difference::Bounds => state.paragraph.resize(format.bounds),
                text::Difference::Shape => {
                    state.paragraph = text::Paragraph::with_spans(
                        format.with_content(state.runs.spans.as_slice()),
                    );
                }
            }
            *state.colored.get_mut() = None;
            state.decorations = decoration::layout(&state.paragraph, &state.runs);
            state.paragraph.min_bounds()
        });
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut R,
        theme: &Theme,
        defaults: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if !layout.bounds().intersects(viewport) {
            return;
        }
        let state = tree.state.downcast_ref::<State<R::Paragraph>>();

        let paragraph = &state.paragraph;
        let anchor = layout
            .bounds()
            .anchor(paragraph.min_bounds(), self.align_x, self.align_y);
        let offset = anchor - Point::ORIGIN;
        let hovered = state.decorations.hit(cursor, anchor, viewport);
        let colors = || state.runs.paint.iter().map(|paint| paint.color(theme));
        let mut colored = state.colored.borrow_mut();
        let ink = if state.decorations.themed {
            colored.take_if(|(palette, _)| palette.iter().copied().ne(colors()));
            let (_, ink) = colored.get_or_insert_with(|| {
                let palette: Vec<_> = colors().collect();
                let mut spans = state.runs.spans.clone();
                for (span, color) in spans.iter_mut().zip(&palette) {
                    span.color = color.or(span.color);
                }
                let text = self
                    .format(renderer, paragraph.bounds())
                    .with_content(spans.as_slice());
                (palette, text::Paragraph::with_spans(text))
            });
            ink
        } else {
            paragraph
        };
        let style = <Theme as Catalog>::style(theme, &self.class);
        let color = style.color.unwrap_or(defaults.text_color);
        state
            .decorations
            .draw(renderer, theme, offset, color, hovered, &state.runs);
        let marks = theme.marks();
        for mark in paragraph.marks() {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: mark.bounds + offset,
                    ..Default::default()
                },
                if mark.active {
                    marks.active
                } else {
                    marks.color
                },
            );
        }
        renderer.fill_paragraph(ink, anchor, color, *viewport);
        for region in paragraph.selection() {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: *region + (anchor - Point::ORIGIN),
                    ..Default::default()
                },
                style.selection.unwrap_or_else(|| theme.selection()),
            );
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        _renderer: &R,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State<R::Paragraph>>();
        if state.decorations.links.is_empty() {
            return;
        }
        let anchor =
            layout
                .bounds()
                .anchor(state.paragraph.min_bounds(), self.align_x, self.align_y);
        let hovered = state.decorations.hit(cursor, anchor, viewport);
        if hovered != state.hovered {
            state.hovered = hovered;
            if !matches!(event, Event::Window(_)) {
                shell.request_redraw();
            }
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(Button::Left)) => {
                state.pressed = hovered;
                if hovered.is_some() {
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                if let Some(index) = state.pressed.take()
                    && hovered == Some(index)
                    && let Some(uri) = &state.runs.spans[index].link
                    && let Some(message) = self.spans.click(uri)
                {
                    shell.publish(message);
                }
            }
            _ => {}
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        _viewport: &Rectangle,
        _renderer: &R,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State<R::Paragraph>>();
        let bounds = layout.bounds();
        let anchor = bounds.anchor(state.paragraph.min_bounds(), self.align_x, self.align_y);
        operation.text(
            None,
            bounds,
            &mut Operand {
                state,
                anchor,
                selectable: self.selectable.unwrap_or(true),
            },
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        _renderer: &R,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State<R::Paragraph>>();
        let bounds = layout.bounds();
        let anchor = bounds.anchor(state.paragraph.min_bounds(), self.align_x, self.align_y);
        if state.decorations.hit(cursor, anchor, viewport).is_some() {
            return mouse::Interaction::Pointer;
        }
        if self.selectable.unwrap_or(true)
            && cursor.is_over(*viewport)
            && cursor.is_over(bounds)
            && cursor
                .position_from(anchor)
                .is_some_and(|point| state.paragraph.hit_glyph(point))
        {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::None
        }
    }
}

impl<'a, Message: 'a> From<RichText<'a>> for Element<'a, Message, Theme, Renderer> {
    fn from(rich: RichText<'a>) -> Self {
        rich._boxed()
    }
}

impl<'a, Message: 'a> From<RichText<'a>> for View<'a, Message> {
    fn from(widget: RichText<'a>) -> Self {
        View::new(widget)
    }
}

impl<'a, Message: 'a> Compose<Message> for RichText<'a> {
    fn inherit(&mut self, from: &Inherited) {
        self.selectable = self.selectable.or(from.selectable());
        self.font = self.font.or(from.font());
        self.leading = self.leading.or(from.line_height());
        // Spans that set no size or weight of their own take the inherited
        // one, so `.size(Sm)` on an enclosing button cascades into them.
        if let Some(size) = from.text_size() {
            let pixels = size.text_size();
            if self.size.is_none() {
                self.size = Some(Pixels(pixels));
            }
            for s in self.spans.iter_mut() {
                *s = std::mem::replace(s, span("")).fallback_size(pixels);
            }
        }
        if let Some(weight) = from.weight() {
            let w: font::Weight = weight.into();
            for s in self.spans.iter_mut() {
                *s = std::mem::replace(s, span("")).fallback_weight(w);
            }
        }
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        (*self).into()
    }
}

/// Build a [`RichText`] from a comma-separated list of [`Span`]s. Mirrors
/// the shape of `row!` / `column!`.
///
/// ```ignore
/// rich_text![
///     span("Required Field ").medium(),
///     span("*").color(Token::Destructive),
/// ]
/// ```
#[macro_export]
macro_rules! rich_text {
    () => {
        $crate::rich_text::rich_text(::std::iter::empty::<$crate::rich_text::Span<'_>>())
    };
    ($($span:expr),+ $(,)?) => {
        $crate::rich_text::rich_text([
            $(::core::convert::Into::<$crate::rich_text::Span<'_>>::into($span)),+
        ])
    };
}
