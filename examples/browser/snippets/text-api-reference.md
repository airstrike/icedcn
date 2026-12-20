## API Reference

Typography is a set of constructors and two composed widgets. Most constructors return a `Text`. Its builders set the size, weight and style.

### Constructors

```api
/// Creates 30px semibold text with -0.025em letter spacing.
text::h1(content: impl IntoFragment) -> Text

/// Creates 20px medium-weight text with -0.025em letter spacing.
text::h2(content: impl IntoFragment) -> Text

/// Creates 18px medium-weight text with -0.025em letter spacing.
text::h3(content: impl IntoFragment) -> Text

/// Creates 16px medium-weight text with -0.025em letter spacing.
text::h4(content: impl IntoFragment) -> Text

/// Creates a 16px paragraph.
text::p(content: impl IntoFragment) -> Text

/// Creates a 20px lead paragraph in the muted color.
text::lead(content: impl IntoFragment) -> Text

/// Creates 18px semibold text.
text::large(content: impl IntoFragment) -> Text

/// Creates 14px text.
text::small(content: impl IntoFragment) -> Text

/// Creates 14px text in the muted color.
text::muted(content: impl IntoFragment) -> Text

/// Creates 14px medium-weight text for a label beside a control. The line
/// height is 1.
text::label(content: impl IntoFragment) -> Text

/// Creates 14px text in the destructive color for a field error.
text::error(content: impl IntoFragment) -> Text

/// Creates 12px text.
text::xs(content: impl IntoFragment) -> Text

/// Creates 14px text. It is the same as `text::small`.
text::sm(content: impl IntoFragment) -> Text

/// Creates 16px text. It is the same as `text::p`.
text::md(content: impl IntoFragment) -> Text

/// Creates 18px semibold text. It is the same as `text::large`.
text::lg(content: impl IntoFragment) -> Text

/// Creates 20px text.
text::xl(content: impl IntoFragment) -> Text

/// Creates 24px text.
text::xl2(content: impl IntoFragment) -> Text

/// Creates 30px text.
text::xl3(content: impl IntoFragment) -> Text

/// Creates 14px text. It is the same as `text::small` and is exported at the
/// crate root.
text(content: impl IntoFragment) -> Text

/// Creates a ruled article table. The columns are as wide as their content,
/// the header cells wrap and every other body row has a muted background.
text::table(
    headers: [impl IntoFragment; N],
    rows: impl IntoIterator<Item = [impl IntoFragment; N]>,
) -> Container

/// Creates 14px semibold monospace text on a muted highlight with `[2, 5]` of
/// span padding. Each wrapped line has its own highlight.
text::inline_code(content: impl IntoFragment) -> RichText

/// Creates an italic quote with a 2px rule on the left and a 24px gap.
text::blockquote(content: impl IntoFragment) -> text::Blockquote

/// Creates a bulleted list with a 24px marker column, a hanging indent and 8px
/// between items. Empty input gives an empty list.
text::list(items: impl IntoIterator<Item = impl IntoFragment>) -> text::List
```

`IntoFragment` is implemented for `&str`, `String` and `Cow<str>`. The color of the text is inherited unless the constructor sets one.

The Typography examples use a larger article scale than these defaults. Their h1 is 36/40px and extra-bold. The next levels are semibold at 30/36, 24/32 and 20/28px. The lines of the isolated h1 are balanced and centered. The article title is left aligned.

### `text::Text`

```api
/// Sets the font size. A `text::size` step or a control `Size` also sets the
/// line height. A number sets only the size. The line height is inherited.
.size(size: impl Into<Size>)

/// Sets the font weight: a `Weight` variant or a number.
.weight(weight: impl Into<Weight>)

/// Sets the weight to `Weight::Medium`.
.medium()

/// Sets the weight to `Weight::Semibold`.
.semibold()

/// Sets the weight to `Weight::Bold`.
.bold()

/// Sets the italic style of the active font.
.italic()

/// Sets the font family.
.font(font: impl Into<Font>)

/// Sets the line height. Use `Pixels(28.0)` for a fixed line box or a ratio
/// such as `text::leading::SNUG` or `1.5` scaled by the size. This takes
/// priority over the line height of the size.
.line_height(line_height: impl Into<LineHeight>)

/// Sets the letter spacing in `em`.
.letter_spacing(spacing: impl Into<Em>)

/// Sets the width. The default is `Shrink`. Use `.width(Fill)` for paragraph
/// copy that fills its parent.
.width(width: impl Into<Length>)

/// Sets the height, for example to two line heights.
.height(height: impl Into<Length>)

/// Aligns the lines within the width of the text. It is used with
/// `.width(Fill)`.
.align_x(alignment: impl Into<text::Alignment>)

/// Sets the line-breaking strategy, including balanced headlines.
.wrapping(wrapping: text::Wrapping)

/// Cuts off the last visible line with an ellipsis.
.ellipsis(ellipsis: text::Ellipsis)

/// Sets whether the text can be selected. The default is `true` outside
/// button labels.
.selectable(selectable: bool)

/// Sizes the text as the title of the nearest Card unless `.size(..)` is set.
.card_title()

/// Sets the style: `theme::text::Foreground`, `Muted`, `Link`, `Destructive`,
/// a tweaked `Spec` such as `Foreground + alpha(0.5)`, or a closure.
.style(style: impl Into<text::StyleFn>)
```

### `text::Blockquote`

```api
/// Sets the text size of the quote. The default is 16px (`text::size::BASE`).
.size(size: impl Into<Size>)

/// Sets the style of the quote. The default is `theme::text::Foreground`.
.style(style: impl Into<text::StyleFn>)
```

The rule and the quote are laid out in one row. The space above and below the quote is set with the `.spacing(..)` of the enclosing column.

### `text::List`

Each item has its own bullet in a 24px marker column, so wrapped lines are aligned with the item text. Items are 16px text in the foreground color, 8px apart. The space around the list is set on its parent. The list has no builders.

### Line height

A size step sets a line height ratio. The ratio is inherited by children and multiplied by their own size, so 28px text inside a 14px card has 40px lines. A `Pixels(..)` line height is inherited as pixels. Text outside any container has a 1.5 ratio.

### `text::size` constants

Each step is a `Size` with a font size and a line height ratio. `.text_size()` returns the pixel size alone.

| Constant | Size (px) | Line height |
| --- | --- | --- |
| `text::size::XS` | 12 | 16px (4/3) |
| `text::size::SM` | 14 | 20px (10/7) |
| `text::size::BASE` | 16 | 24px (1.5) |
| `text::size::LG` | 18 | 28px (14/9) |
| `text::size::XL` | 20 | 28px (1.4) |
| `text::size::XL2` | 24 | 32px (4/3) |
| `text::size::XL3` | 30 | 36px (1.2) |
| `text::size::XL4` | 36 | 40px (10/9) |
| `text::size::XL5` … `XL9` | 48 … 128 | 1 |

### `text::leading` constants

`NONE` (1), `TIGHT` (1.25), `SNUG` (1.375), `NORMAL` (1.5), `RELAXED` (1.625) and `LOOSE` (2) are ratios.

### `Size`

| Variant | `text_size()` (px) | Notes |
| --- | --- | --- |
| `Size::Xs` | 12 | Extra-small text, 16px lines. |
| `Size::Sm` | 12.8 | Small text. The line height is inherited. |
| `Size::Default` | 14 | Default body size, 20px lines. |
| `Size::Lg` | 14 | Same text as `Default`. Sets the height of a control. |
| `Size::Icon` | 14 | Same text as `Default`. Sets the size of a square icon control. |
| `Size::Custom(v)` | `v` | Any pixel size. The line height is inherited. `f32`, `u16` and `i32` convert into it. |
| `Size::Text { size, leading }` | `size` | A size with its line height ratio, as in `text::size`. |

### `Weight`

`Thin`, `ExtraLight`, `Light`, `Normal`, `Medium`, `Semibold`, `Bold`, `ExtraBold`, `Black`, `Custom(u16)`. The numeric variant is clamped to the nearest supported font weight (100–900).

### `rich_text(spans)`

```api
/// Creates a paragraph of spans with different styles. The spans may be
/// borrowed from the app state, as in `rich_text(&self.spans)`.
rich_text(spans: impl AsRef<[Span]>) -> RichText

/// Creates a paragraph from spans and strings.
rich_text![span: impl Into<Span>, ..] -> RichText

/// Creates a span of text.
span(fragment: impl IntoFragment) -> Span

/// Creates an empty paragraph.
RichText::new() -> RichText

/// Creates a paragraph of spans. It is the same as `rich_text(spans)`.
RichText::with_spans(spans: impl AsRef<[Span]>) -> RichText
```

A theme `Token` may be set as the color of each `Span`. The token is resolved against the active palette at draw time, so the same widget is correct in light and dark modes.

```rust
use icedcn::rich_text;
use icedcn::theme::Token;
use icedcn::widget::rich_text::span;
use icedcn::widget::text;

rich_text![
    span("Required Field ")
        .size(text::size::SM)
        .medium(),
    span("*")
        .size(text::size::SM)
        .color(Token::Destructive),
]
```

`From<&str>` and `From<String>` are implemented for `Span`, so `rich_text!["plain ", span("bold").bold()]` is valid. `span("hi") + Token::Destructive` is short for `.color(..)`.

A span with `.link(link)` links to a value of any type, such as a URL. `.on_link_click(f)` on the rich text turns a clicked link into a message, as in iced. No handler is required for text without links.

#### `rich_text::Span`

```api
/// Sets the font size.
.size(size: impl Into<Size>)

/// Sets the font weight.
.weight(weight: impl Into<Weight>)

/// Sets the weight to `Weight::Medium`.
.medium()

/// Sets the weight to `Weight::Semibold`.
.semibold()

/// Sets the weight to `Weight::Bold`.
.bold()

/// Sets the italic style.
.italic()

/// Sets the font family.
.font(font: impl Into<Font>)

/// Sets the line height.
.line_height(line_height: impl Into<LineHeight>)

/// Sets the letter spacing.
.letter_spacing(letter_spacing: impl Into<Em>)

/// Sets the color: a theme `Token` resolved against the palette at draw time
/// or a fixed `Color`.
.color(color: impl Into<Token>)

/// Sets one color for light themes and another for dark themes.
.color_pair(light: impl Into<Token>, dark: impl Into<Token>)

/// Sets the padding. Horizontal padding is part of the text layout. Vertical
/// padding extends the highlight.
.padding(padding: impl Into<Padding>)

/// Paints a highlight behind each wrapped part of the span: a `Token`, a
/// `Color` or any `Background`, such as a gradient.
.background(background: impl Into<Highlight>)

/// Sets the border and corner radius of the highlight.
.border(border: impl Into<Border>)

/// Links the span to `link`. A linked span is underlined and has a pointer
/// cursor. On a click `link` is passed to the `.on_link_click(..)` of the
/// rich text.
.link(link: Link)

/// Draws an underline in the text color of the span.
.underline(enabled: bool)

/// Breaks the underline where glyphs cross it. The default is `true`. It does
/// not enable the underline.
.skip_ink(enabled: bool)

/// Sets the opacity of the underline. A hovered link is underlined in the
/// full text color.
.underline_opacity(opacity: f32)

/// Draws a line through the span in its text color.
.strikethrough(enabled: bool)

/// Adds an OpenType feature, such as tabular numbers.
.font_feature(feature: impl Into<font::Feature>)

/// Replaces all OpenType features.
.font_features(features: Vec<font::Feature>)

/// Adds a font variation, such as an exact `wght`.
.font_variation(variation: font::Variation)

/// Replaces all font variations.
.font_variations(variations: Vec<font::Variation>)

/// Returns a span that owns its text.
.to_static() -> Span
```

`.font`, `.color`, `.background`, `.border` and `.link` each have a `_maybe` twin that takes an `Option`.

#### `rich_text::RichText`

```api
/// Sets the message published with the link of a clicked span.
.on_link_click(on_click: impl Fn(Link) -> Message)

/// Sets the font size of spans without their own. A `text::size` step also
/// sets its line height.
.size(size: impl Into<Size>)

/// Sets the font used to shape and draw the paragraph.
.font(font: impl Into<Font>)

/// Sets the line height.
.line_height(line_height: impl Into<LineHeight>)

/// Sets the width. The default is `Length::Fit`.
.width(width: impl Into<Length>)

/// Sets the height. The default is `Length::Fit`.
.height(height: impl Into<Length>)

/// Sets the horizontal alignment.
.align_x(alignment: impl Into<text::Alignment>)

/// Sets the vertical alignment.
.align_y(alignment: impl Into<Vertical>)

/// Centers the text both ways.
.center()

/// Sets whether the text can be selected. The default is `true` outside
/// button labels.
.selectable(selectable: bool)

/// Sets the wrapping strategy.
.wrapping(wrapping: text::Wrapping)

/// Sets how text that overflows its bounds is cut off.
.ellipsis(ellipsis: text::Ellipsis)

/// Sets the letter spacing.
.letter_spacing(letter_spacing: impl Into<Em>)

/// Adds an OpenType feature to the whole text.
.font_feature(feature: impl Into<font::Feature>)

/// Replaces all OpenType features of the whole text.
.font_features(features: Vec<font::Feature>)

/// Adds a font variation to the whole text.
.font_variation(variation: font::Variation)

/// Replaces all font variations of the whole text.
.font_variations(variations: Vec<font::Variation>)

/// Sets the color of spans without their own.
.color(color: impl Into<Token>)

/// Sets the color of spans without their own if `color` is `Some`.
.color_maybe(color: Option<impl Into<Token>>)

/// Sets the style class for spans without their own color.
.style(style: impl Into<text::StyleFn>)

/// Sets the style class. It is the same as `.style(..)` under iced's name.
.class(class: impl Into<text::StyleFn>)
```

### Style variants

Variants passed to `.style(..)` on `Text`, `Blockquote` or `RichText`:

| Variant | Description |
| --- | --- |
| `theme::text::Default` | Inherits the parent color. |
| `theme::text::Foreground` | Body foreground color. |
| `theme::text::Muted` | Secondary text color. |
| `theme::text::Link` | Primary brand color for link text. |
| `theme::text::Destructive` | Destructive and error color. |

Tweaks are added with `+`: `Foreground + alpha(0.5)`, `Default + Fg::Primary`.
