### Content

```api
/// Creates the content from a string or a list of `code_block::line`s.
code_block::content(body: impl Into<Body>) -> code_block::Content

/// Sets the language or alias for highlighting. Examples include `"rust"`,
/// `"toml"` and `"sh"`. `"ansi"` draws terminal colors. Other languages are
/// drawn as plain text.
.language(language: impl Into<Cow<str>>)

/// Sets the state of one-based lines. Examples include `7`, `6..=10` and
/// `6..11`.
.line_style(
    lines: impl Into<code_block::LineRange>,
    style: code_block::LineStyle,
)

/// Wraps long lines instead of scrolling. The default is `false`.
.wrap(wrap: bool)

/// Numbers each line. The numbers cannot be selected. The default is `false`.
.line_numbers(line_numbers: bool)

/// Sets the number of the first line when line numbers are on. The default is
/// 1.
.start_line(first: usize)

/// Sets the maximum height in pixels.
.max_height(height: impl Into<Pixels>)

/// Sets the height in pixels or to `Fill` to fill the block's parent. Content
/// that does not fit is scrolled.
.height(height: impl Into<Length>)

/// Clips content capped by `.max_height(..)` instead of scrolling it
/// vertically. The default is `false`.
.collapsed(collapsed: bool)

/// Includes the content in keyboard traversal so that it can be scrolled with
/// the keyboard. The default is `true`.
.focusable(focusable: bool)

/// Sets the id used by focus and scroll operations.
.id(id: impl Into<Id>)

/// Sets the font of the code and the line numbers. The default is
/// `Font::MONOSPACE`.
.font(font: impl Into<Font>)

/// Makes the source editable in place. The source is the controlled value.
/// Each edit publishes the complete new source.
.on_input(on_input: impl Fn(String) -> Message)

/// Makes the content editable in place with `source` as its initial value. The
/// text is kept in the block. `.on_input(..)` only reports edits.
.default_value(source: impl Into<String>)
```

Syntax colors require the `highlighter` or `markdown` feature.
