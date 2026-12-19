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
use std::marker::PhantomData;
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
use crate::core::window;
use crate::core::gradient;
use crate::core::{
    Background, Border, Color, Element, Em, Event, Font, Gradient, Layout, Length, Padding, Pixels,
    Point, Rectangle, Shell, Size, Text, Widget,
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
/// skip descending strokes by default, as in CSS. A span with a
/// [`link`](Self::link) publishes its message when clicked.
#[derive(Debug, Clone)]
pub struct Span<'a, Message = ()> {
    run: text::Span<'a>,
    link: Option<Message>,
    weight: Option<font::Weight>,
    italic: bool,
    paint: Paint,
}

/// Create a [`Span`] with the given text fragment.
pub fn span<'a, Message>(fragment: impl text::IntoFragment<'a>) -> Span<'a, Message> {
    Span::new(text::Span::new(fragment))
}

impl<'a, Message> Span<'a, Message> {
    fn new(run: text::Span<'a>) -> Self {
        Self {
            run,
            link: None,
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

    /// Override the font for this run, if any.
    pub fn font_maybe(mut self, font: Option<impl Into<Font>>) -> Self {
        self.run.font = font.map(Into::into);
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

    /// Paint a background behind this span's wrapped regions: a theme
    /// [`Token`], a `Color` or any `Background`, such as a gradient.
    ///
    /// ```
    /// use icedcn_core::theme::Token;
    /// use iced_core::{Color, Degrees, gradient};
    /// use icedcn_widget::rich_text::{Span, rich_text, span};
    ///
    /// let spans: [Span; 3] = [
    ///     span("token").background(Token::Muted).color(Token::Primary),
    ///     span("color").background(Color::BLACK).color(Color::WHITE),
    ///     span("gradient").background(
    ///         gradient::Linear::new(Degrees(90.0))
    ///             .add_stop(0.0, Color::BLACK)
    ///             .add_stop(1.0, Color::WHITE),
    ///     ),
    /// ];
    /// let _ = rich_text(spans).color(Color::BLACK).color(Token::Foreground);
    /// ```
    pub fn background(self, background: impl Into<Highlight>) -> Self {
        self.background_maybe(Some(background))
    }

    /// Paint a background behind this span, if any.
    pub fn background_maybe(mut self, background: Option<impl Into<Highlight>>) -> Self {
        match background.map(Into::into) {
            Some(Highlight::Token(token)) => self.paint.background = Some(token),
            Some(Highlight::Background(background)) => {
                self.paint.background = None;
                self.run = self.run.background(background);
            }
            None => {}
        }
        self
    }

    /// Set the border of the span highlight.
    pub fn border(self, border: impl Into<Border>) -> Self {
        self.border_maybe(Some(border))
    }

    /// Set the border of the span highlight, if any.
    pub fn border_maybe(mut self, border: Option<impl Into<Border>>) -> Self {
        self.run = self.run.border_maybe(border);
        self
    }

    /// Make this span a link that publishes `message` when clicked. Links
    /// are underlined and show a pointer cursor.
    ///
    /// ```
    /// use icedcn_widget::{View, rich_text, span};
    ///
    /// #[derive(Debug, Clone)]
    /// enum Message {
    ///     OpenSettings,
    /// }
    ///
    /// let view: View<Message> = rich_text([
    ///     span("Change this in "),
    ///     span("Settings").link(Message::OpenSettings),
    /// ])
    /// .into();
    /// ```
    pub fn link(self, message: Message) -> Self {
        self.link_maybe(Some(message))
    }

    /// Make this span a link, if `message` is some.
    pub fn link_maybe(mut self, message: Option<Message>) -> Self {
        self.link = message;
        self
    }

    /// Strike through this span in its text color.
    pub fn strikethrough(mut self, enabled: bool) -> Self {
        self.run.strikethrough = enabled;
        self
    }

    /// Add an OpenType feature, such as tabular numbers, to this span.
    pub fn font_feature(mut self, feature: impl Into<font::Feature>) -> Self {
        self.run.font_features.push(feature.into());
        self
    }

    /// Set all the OpenType features of this span.
    pub fn font_features(mut self, features: Vec<font::Feature>) -> Self {
        self.run.font_features = features;
        self
    }

    /// Add a font variation, such as an exact `wght`, to this span.
    pub fn font_variation(mut self, variation: font::Variation) -> Self {
        self.run.font_variations.push(variation);
        self
    }

    /// Set all the font variations of this span.
    pub fn font_variations(mut self, variations: Vec<font::Variation>) -> Self {
        self.run.font_variations = variations;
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
    /// let _: icedcn_widget::View = rich_text([
    ///     span("guide").underline(true),
    ///     span("guide").underline(true).skip_ink(false),
    /// ])
    /// .into();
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

    /// Color this span with a theme [`Token`] or a fixed `Color`.
    ///
    /// A token resolves against the active palette at draw time, so the
    /// same span renders correctly in both light and dark modes.
    pub fn color(self, color: impl Into<Token>) -> Self {
        self.color_maybe(Some(color))
    }

    /// Color this span, if `color` is some.
    pub fn color_maybe(mut self, color: Option<impl Into<Token>>) -> Self {
        self.paint.color = color.map(Into::into).map(|color| (color, color));
        self
    }

    /// Use different span colors for light and dark themes.
    pub fn color_pair(mut self, light: impl Into<Token>, dark: impl Into<Token>) -> Self {
        self.paint.color = Some((light.into(), dark.into()));
        self
    }

    fn shaped_size(&self, cascade: Cascade) -> Option<Pixels> {
        self.run.size.or(cascade.size)
    }

    fn shaped_font(&self, cascade: Cascade) -> Option<Font> {
        let mut font = self.run.font;
        if self.italic {
            font = Some(font.unwrap_or(cascade.font).style(font::Style::Italic));
        }
        if let Some(weight) = self.weight.or(cascade.weight) {
            font = Some(font.unwrap_or(cascade.font).weight(weight));
        }
        font
    }

    /// The run to shape, carrying its link's id: the position of the link's
    /// first span. A click hands that position back to the content.
    fn to_run(&self, link: Option<usize>, cascade: Cascade) -> (Run, Paint) {
        let own = self.run.clone().to_static();
        let run = text::Span {
            text: own.text,
            size: self.shaped_size(cascade),
            line_height: own.line_height,
            font: self.shaped_font(cascade),
            color: own.color,
            link,
            highlight: own.highlight,
            padding: own.padding,
            underline: own.underline,
            strikethrough: own.strikethrough,
            letter_spacing: own.letter_spacing,
            font_features: own.font_features,
            font_variations: own.font_variations,
        };
        (run, self.paint)
    }

    /// Whether [`Self::to_run`] would produce `run`, without building it.
    fn shapes_as(&self, link: Option<usize>, cascade: Cascade, run: &Run, paint: &Paint) -> bool {
        let own = &self.run;
        self.paint == *paint
            && own.text == run.text
            && self.shaped_size(cascade) == run.size
            && self.shaped_font(cascade) == run.font
            && own.line_height == run.line_height
            && own.color == run.color
            && own.letter_spacing == run.letter_spacing
            && own.font_features == run.font_features
            && own.font_variations == run.font_variations
            && own.padding == run.padding
            && own.highlight == run.highlight
            && own.underline == run.underline
            && own.strikethrough == run.strikethrough
            && link == run.link
    }
}

/// What a span's [`background`](Span::background) paints.
///
/// A theme [`Token`] or a color resolves against the active palette at draw
/// time; any other `Background`, such as a gradient, is painted as given.
#[derive(Debug, Clone, PartialEq)]
pub enum Highlight {
    /// A theme color.
    Token(Token),
    /// A fixed background.
    Background(Background),
}

impl From<Token> for Highlight {
    fn from(token: Token) -> Self {
        Self::Token(token)
    }
}

impl From<Color> for Highlight {
    fn from(color: Color) -> Self {
        Self::Token(color.into())
    }
}

impl From<icedcn_core::Color> for Highlight {
    fn from(color: icedcn_core::Color) -> Self {
        Self::Token(color.into())
    }
}

impl From<Background> for Highlight {
    fn from(background: Background) -> Self {
        match background {
            Background::Color(color) => color.into(),
            background => Self::Background(background),
        }
    }
}

impl From<icedcn_core::Background> for Highlight {
    fn from(background: icedcn_core::Background) -> Self {
        Background::from(background).into()
    }
}

impl From<Gradient> for Highlight {
    fn from(gradient: Gradient) -> Self {
        Self::Background(gradient.into())
    }
}

impl From<gradient::Linear> for Highlight {
    fn from(gradient: gradient::Linear) -> Self {
        Self::Background(gradient.into())
    }
}

/// What a [`RichText`] passes down to spans that leave these unset.
#[derive(Debug, Clone, Copy)]
struct Cascade {
    font: Font,
    size: Option<Pixels>,
    weight: Option<font::Weight>,
}

// `&str` / `String` ergonomics: `rich_text![span("..."), "literal"]` works.
impl<'a, Message> From<&'a str> for Span<'a, Message> {
    fn from(s: &'a str) -> Self {
        span(s)
    }
}

impl<Message> From<String> for Span<'_, Message> {
    fn from(s: String) -> Self {
        span(s)
    }
}

// Compose with a `Token` via `+` — `span("hi") + Token::Destructive`.
impl<'a, Message> Add<Token> for Span<'a, Message> {
    type Output = Span<'a, Message>;
    fn add(self, rhs: Token) -> Span<'a, Message> {
        self.color(rhs)
    }
}

/// A bunch of inline [`Span`]s rendered as a single text widget.
///
/// Theme-aware: each span's [`Token`] color is resolved against the active
/// palette at draw time, so swapping themes re-colors spans correctly.
///
/// The spans can be owned (a `Vec` or an array) or borrowed from the
/// application's state (`&[Span]`), which spares a copy on every view.
pub struct RichText<'a, Message = (), S = Vec<Span<'a, Message>>> {
    font: Option<iced_core::Font>,
    spans: S,
    size: Option<Pixels>,
    /// The cascade's size and weight, for spans that set none.
    span_size: Option<Pixels>,
    span_weight: Option<font::Weight>,
    line_height: Option<text::LineHeight>,
    /// The leading of the `text-*` step or the cascade; `line_height` wins.
    leading: Option<text::LineHeight>,
    width: Length,
    height: Length,
    align_x: Alignment,
    align_y: alignment::Vertical,
    selectable: Option<bool>,
    wrapping: Wrapping,
    ellipsis: text::Ellipsis,
    letter_spacing: Em,
    font_features: Vec<font::Feature>,
    font_variations: Vec<font::Variation>,
    /// The color of spans without their own; wins over the style's.
    color: Option<Token>,
    /// Default color applied to spans that lack their own `color`. Driven
    /// by the catalog (so call sites can `style(theme::text::Foreground)`
    /// to set a baseline) — but most sites don't need it.
    class: <Theme as Catalog>::Class<'a>,
    message: PhantomData<fn() -> Message>,
}

/// Create a [`RichText`] from spans it owns, such as a `Vec` or an array,
/// or from spans borrowed from the application's state.
///
/// ```
/// use icedcn_widget::{RichText, Span, View, rich_text, span};
///
/// struct Note {
///     spans: Vec<Span<'static>>,
/// }
///
/// impl Note {
///     fn view(&self) -> View<'_> {
///         rich_text(&self.spans).into()
///     }
/// }
/// ```
pub fn rich_text<'a, Message, S: AsRef<[Span<'a, Message>]>>(spans: S) -> RichText<'a, Message, S> {
    RichText::new(spans)
}

impl<'a, Message, S> RichText<'a, Message, S> {
    fn new(spans: S) -> Self {
        Self {
            font: None,
            spans,
            size: None,
            span_size: None,
            span_weight: None,
            line_height: None,
            leading: None,
            width: Length::Shrink,
            height: Length::Shrink,
            align_x: Alignment::Default,
            align_y: alignment::Vertical::Top,
            selectable: None,
            wrapping: Wrapping::default(),
            ellipsis: text::Ellipsis::None,
            letter_spacing: Em::default(),
            font_features: Vec::new(),
            font_variations: Vec::new(),
            color: None,
            class: <Theme as Catalog>::default(),
            message: PhantomData,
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
            ellipsis: self.ellipsis,
            letter_spacing: self.letter_spacing,
            font_features: self.font_features.clone(),
            font_variations: self.font_variations.clone(),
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

    /// Center the text both ways.
    pub fn center(self) -> Self {
        self.align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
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

    /// Set how text that overflows its bounds is cut off.
    pub fn ellipsis(mut self, ellipsis: text::Ellipsis) -> Self {
        self.ellipsis = ellipsis;
        self
    }

    /// Set the letter spacing.
    pub fn letter_spacing(mut self, letter_spacing: impl Into<Em>) -> Self {
        self.letter_spacing = letter_spacing.into();
        self
    }

    /// Add an OpenType feature to the whole text.
    pub fn font_feature(mut self, feature: impl Into<font::Feature>) -> Self {
        self.font_features.push(feature.into());
        self
    }

    /// Set all the OpenType features of the whole text.
    pub fn font_features(mut self, features: Vec<font::Feature>) -> Self {
        self.font_features = features;
        self
    }

    /// Add a font variation to the whole text.
    pub fn font_variation(mut self, variation: font::Variation) -> Self {
        self.font_variations.push(variation);
        self
    }

    /// Set all the font variations of the whole text.
    pub fn font_variations(mut self, variations: Vec<font::Variation>) -> Self {
        self.font_variations = variations;
        self
    }

    /// Color spans without their own with a theme [`Token`] or a fixed
    /// `Color`.
    pub fn color(self, color: impl Into<Token>) -> Self {
        self.color_maybe(Some(color))
    }

    /// Color spans without their own, if `color` is some.
    pub fn color_maybe(mut self, color: Option<impl Into<Token>>) -> Self {
        self.color = color.map(Into::into);
        self
    }

    /// Set the catalog class for the default span color (analogous to
    /// iced's `Rich::style`).
    pub fn style(mut self, style: impl Into<iced_widget::text::StyleFn<'a, Theme>>) -> Self {
        self.class = style.into();
        self
    }
}

/// A shaped span. Its link is the position of the link's first span.
type Run = text::Span<'static, usize>;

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
    fn collect<'s, 'a: 's, Message: 's>(
        spans: impl Iterator<Item = (&'s Span<'a, Message>, Option<usize>)>,
        cascade: Cascade,
    ) -> Self {
        let (spans, paint) = spans.map(|(span, link)| span.to_run(link, cascade)).unzip();
        Self {
            spans,
            paint,
            #[cfg(feature = "markdown")]
            source: None,
        }
    }
}

trait Content<Message> {
    /// Bring `runs` up to date, returning whether they changed.
    fn prepare(&self, cascade: Cascade, runs: &mut Runs) -> bool;
    /// The message for a click on the link whose first span is at `index`.
    fn click(&self, index: usize) -> Option<Message>;
}

impl<'a, Message: Clone + 'a, S: AsRef<[Span<'a, Message>]>> Content<Message> for S {
    fn prepare(&self, cascade: Cascade, runs: &mut Runs) -> bool {
        let spans = self.as_ref();
        // A typed link is its own span; messages can't be compared to merge them.
        let link = |(index, span): (usize, &Span<'a, Message>)| span.link.as_ref().map(|_| index);
        // Compare in place and copy only when something changed.
        let same = runs.spans.len() == spans.len()
            && spans
                .iter()
                .enumerate()
                .zip(runs.spans.iter().zip(&runs.paint))
                .all(|((index, span), (run, paint))| {
                    span.shapes_as(link((index, span)), cascade, run, paint)
                });
        if !same {
            let linked = spans.iter().enumerate().map(|entry| (entry.1, link(entry)));
            *runs = Runs::collect(linked, cascade);
        }
        !same
    }

    fn click(&self, index: usize) -> Option<Message> {
        self.as_ref().get(index)?.link.clone()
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

impl<'a, Message> FromIterator<Span<'a, Message>> for RichText<'a, Message> {
    fn from_iter<I: IntoIterator<Item = Span<'a, Message>>>(spans: I) -> Self {
        Self::new(spans.into_iter().collect())
    }
}

impl<Message, S> Meta for RichText<'_, Message, S> {}

// Generic over the renderer, as iced's text widgets are, so the paragraph is
// the renderer's own type rather than a concrete one fixed by features.
impl<'a, Message: 'a, R: text::Renderer, S: Content<Message>> Widget<Message, Theme, R>
    for RichText<'a, Message, S>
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
        let cascade = Cascade {
            font: self.font.unwrap_or_else(|| text::Renderer::font(renderer)),
            size: self.span_size,
            weight: self.span_weight,
        };
        let changed = self.spans.prepare(cascade, &mut state.runs);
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
        let color = self
            .color
            .map(|token| token.resolve(theme).into())
            .or(style.color)
            .unwrap_or(defaults.text_color);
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
        // Hover only changes with the cursor or the layout. A tap on a touch
        // screen presses without moving the cursor first.
        if !matches!(
            event,
            Event::Mouse(
                mouse::Event::CursorMoved { .. }
                    | mouse::Event::ButtonPressed(Button::Left)
                    | mouse::Event::ButtonReleased(Button::Left)
            ) | Event::Window(window::Event::RedrawRequested(_))
        ) {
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
                state.pressed = state.hovered;
                if state.hovered.is_some() {
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(Button::Left)) => {
                if let Some(index) = state.pressed.take()
                    && state.hovered == Some(index)
                    && let Some(message) = self.spans.click(index)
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

impl<'a, Message: Clone + 'a, S: AsRef<[Span<'a, Message>]> + 'a> From<RichText<'a, Message, S>>
    for Element<'a, Message, Theme, Renderer>
{
    fn from(rich: RichText<'a, Message, S>) -> Self {
        rich._boxed()
    }
}

impl<'a, Message: Clone + 'a, S: AsRef<[Span<'a, Message>]> + 'a> From<RichText<'a, Message, S>>
    for View<'a, Message>
{
    fn from(widget: RichText<'a, Message, S>) -> Self {
        View::new(widget)
    }
}

impl<'a, Message: Clone + 'a, S: AsRef<[Span<'a, Message>]> + 'a> Compose<Message>
    for RichText<'a, Message, S>
{
    fn inherit(&mut self, from: &Inherited) {
        self.selectable = self.selectable.or(from.selectable());
        self.font = self.font.or(from.font());
        self.leading = self.leading.or(from.line_height());
        // Spans that set no size or weight of their own take the inherited
        // one, so `.size(Sm)` on an enclosing button cascades into them.
        if let Some(size) = from.text_size() {
            let pixels = Pixels(size.text_size());
            self.size = self.size.or(Some(pixels));
            self.span_size = self.span_size.or(Some(pixels));
        }
        if let Some(weight) = from.weight() {
            self.span_weight = self.span_weight.or(Some(weight.into()));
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
        $crate::rich_text::rich_text(::std::vec::Vec::<$crate::rich_text::Span<'_, _>>::new())
    };
    ($($span:expr),+ $(,)?) => {
        $crate::rich_text::rich_text([
            $(::core::convert::Into::<$crate::rich_text::Span<'_, _>>::into($span)),+
        ])
    };
}
