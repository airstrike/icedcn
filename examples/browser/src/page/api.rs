//! API listings laid out like rustdoc's. A ```` ```api ```` block holds
//! entries separated by blank lines, each its `///` lines and then its
//! signature. When the snippet loads, [`prepare`] highlights the
//! signatures as Rust and parses the descriptions as Markdown into the
//! block's `lines`: per entry, the description (if any), the path before the
//! function's name (if any), then one line per signature line. The view
//! splits the code with the same [`entries`] and [`prefix`].
use super::{Snippet, SnippetViewer};
use iced::widget::text::Wrapping;
use iced::widget::{column, lazy, rich_text, span};
use icedcn::widget::markdown::{LineHeight, Viewer};
use icedcn::widget::{Widget, container, markdown, scrollable};
use icedcn::{Element, Padding, Theme};

pub const LANGUAGE: &str = "api";

/// The description's indent below its signature.
const INDENT: f32 = 24.0;

struct Entry<'a> {
    doc: Vec<&'a str>,
    signature: &'a str,
}

fn entries(code: &str) -> impl Iterator<Item = Entry<'_>> {
    code.split("\n\n")
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(|entry| {
            let start = entry
                .lines()
                .take_while(|line| line.starts_with("///"))
                .map(|line| line.len() + 1)
                .sum::<usize>()
                .min(entry.len());
            let doc = entry[..start]
                .lines()
                .map(|line| {
                    let line = &line[3..];
                    line.strip_prefix(' ').unwrap_or(line)
                })
                .collect();
            Entry {
                doc,
                signature: &entry[start..],
            }
        })
}

/// The longest signature line, in characters.
pub fn columns(code: &str) -> Option<usize> {
    entries(code)
        .flat_map(|entry| entry.signature.lines())
        .map(|line| line.chars().count())
        .max()
}

/// Prepares an `api` block for [`SnippetViewer::api`]. A block that doesn't
/// split into entries stays a plain code block.
pub fn prepare(item: markdown::Item) -> markdown::Item {
    match item {
        markdown::Item::CodeBlock {
            language: Some(language),
            code,
            lines,
        } if language == LANGUAGE => match highlight(&code) {
            Some(lines) => markdown::Item::CodeBlock {
                language: Some(language),
                code,
                lines,
            },
            None => markdown::Item::CodeBlock {
                language: None,
                code,
                lines,
            },
        },
        item => item,
    }
}

fn highlight(code: &str) -> Option<Vec<markdown::Text>> {
    let mut lines = Vec::new();
    for entry in entries(code) {
        if !entry.doc.is_empty() {
            let Some(markdown::Item::Paragraph(text)) =
                markdown::parse(&entry.doc.join("\n")).next()
            else {
                return None;
            };
            lines.push(text);
        }
        let count = entry.signature.lines().count();
        if count == 0 {
            return None;
        }
        match prefix(entry.signature) {
            // Highlighted as a function item, the name and arguments read as
            // they do in rustdoc. The `fn` and `{}` lines are dropped.
            Some(prefix) => {
                if prefix.ends_with("::") {
                    // A path reads as one in a `use` item; its other lines are dropped.
                    lines.push(rust(&format!("use\n{prefix}\n_;"), 3)?.swap_remove(1));
                } else if !prefix.is_empty() {
                    lines.push(rust(prefix, 1)?.pop()?);
                }
                let item = format!("fn\n{}\n{{}}", &entry.signature[prefix.len()..]);
                lines.extend(rust(&item, count + 2)?.into_iter().skip(1).take(count));
            }
            None => lines.extend(rust(entry.signature, count)?),
        }
    }
    Some(lines)
}

/// The text before a signature's function name (`.`, `avatar::`), or `None`
/// when it doesn't name a function, as a macro's doesn't.
fn prefix(signature: &str) -> Option<&str> {
    let first = signature.lines().next()?;
    let open = first.find('(')?;
    let name = first[..open]
        .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
        .map_or(0, |i| i + 1);
    let prefix = &first[..name];
    (name < open
        && prefix
            .chars()
            .all(|c| c.is_alphanumeric() || "_:.".contains(c)))
    .then_some(prefix)
}

fn rust(source: &str, count: usize) -> Option<Vec<markdown::Text>> {
    let fence = format!("```rust\n{source}\n```");
    match markdown::parse(&fence).next() {
        Some(markdown::Item::CodeBlock { lines, .. }) if lines.len() == count => Some(lines),
        _ => None,
    }
}

impl SnippetViewer {
    /// Each signature in the code font, its description indented below in the
    /// body font.
    pub(super) fn api<'a>(
        &'a self,
        settings: markdown::Settings,
        code: &'a str,
        lines: &'a [markdown::Text],
    ) -> Element<'a, Snippet, Theme> {
        let mut description = settings.clone();
        description.line_height = LineHeight::Relative(1.5);
        let mut rest = lines;
        let mut listing = column![].spacing(16);
        for entry in entries(code) {
            let doc = match rest.split_first() {
                Some((text, tail)) if !entry.doc.is_empty() => {
                    rest = tail;
                    Some(text)
                }
                _ => None,
            };
            let prefix = prefix(entry.signature)
                .filter(|prefix| !prefix.is_empty())
                .and_then(|_| rest.split_first())
                .map(|(text, tail)| {
                    rest = tail;
                    text
                });
            let (signature, tail) = rest.split_at(entry.signature.lines().count().min(rest.len()));
            rest = tail;

            let key = (
                entry.signature,
                &self.code_theme_id,
                settings.style.code_block_font,
                settings.code_size.0.to_bits(),
            );
            let style = settings.style.clone();
            let font = style.code_block_font;
            let size = settings.code_size;
            let body = lazy(key, move |_| {
                let mut spans = Vec::new();
                if let Some(prefix) = prefix {
                    spans.extend(prefix.spans(style.clone(), Some(&self.map)).iter().cloned());
                }
                for (index, line) in signature.iter().enumerate() {
                    if index > 0 {
                        spans.push(span("\n"));
                    }
                    spans.extend(line.spans(style.clone(), Some(&self.map)).iter().cloned());
                }
                rich_text(spans)
                    .selectable(true)
                    .font(font)
                    .size(size)
                    .wrapping(Wrapping::None)
                    .on_link_click(Snippet::Link)
            })
            .boxed();
            let signature: Element<'a, Snippet, Theme> =
                scrollable::scrollable(body).horizontal().into();
            let mut item = column![signature].spacing(4);
            if let Some(text) = doc {
                let description: Element<'a, Snippet, Theme> =
                    container(self.paragraph(description.clone(), text))
                        .padding(Padding::ZERO.left(INDENT))
                        .into();
                item = item.push(description);
            }
            listing = listing.push(item);
        }
        listing.boxed()
    }
}
