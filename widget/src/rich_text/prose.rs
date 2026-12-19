//! Markdown paragraphs styled as icedcn spans during layout.
use super::{Cascade, Content, RichText, Runs, Span};
use crate::core::{Length, Widget, font, text};
use crate::markdown::{Settings, Style, Text, Uri};
use iced_widget::Renderer;
use icedcn_core::Theme;
use std::sync::Arc;

type StyleLink = fn(Span<'static>) -> Span<'static>;

/// Render a Markdown paragraph using icedcn's rich text. The link style
/// runs when the paragraph is laid out, including after a theme change.
pub fn markdown<'a, Message: 'a>(
    settings: Settings,
    text: &'a Text,
    on_link_click: fn(Uri) -> Message,
    style_link: StyleLink,
) -> impl Widget<Message, Theme, Renderer> + 'a {
    RichText::new(Paragraph {
        text,
        style: settings.style,
        on_link_click,
        style_link,
    })
    .size(settings.text_size.0)
    .width(Length::Fit)
    .height(Length::Fit)
    .line_height(settings.line_height.to_absolute(settings.text_size))
    .selectable(true)
}

struct Paragraph<'a, Message> {
    text: &'a Text,
    style: Style,
    on_link_click: fn(Uri) -> Message,
    style_link: StyleLink,
}

pub(super) struct Source {
    spans: Arc<[text::Span<'static, Uri>]>,
    style_link: StyleLink,
}

impl<Message> Content<Message> for Paragraph<'_, Message> {
    fn prepare(&self, cascade: Cascade, runs: &mut Runs) -> bool {
        let spans = self.text.spans(self.style.clone(), None);
        if runs.source.as_ref().is_some_and(|old| {
            Arc::ptr_eq(&spans, &old.spans) && std::ptr::fn_addr_eq(old.style_link, self.style_link)
        }) {
            return false;
        }
        let styled = spans.iter().cloned().map(|run| {
            let linked = run.link.is_some();
            let mut span = Span::new(unlink(run));
            if linked {
                // Inherit prose color. Keep explicit emphasis and code fonts.
                span.run.color = None;
                let keep_weight = span.run.highlight.is_some()
                    || span
                        .run
                        .font
                        .is_some_and(|f| f.weight != font::Weight::Normal);
                span = (self.style_link)(span);
                if keep_weight {
                    span.weight = None;
                }
            }
            span
        });
        let styled: Vec<Span<'static>> = styled.collect();
        // Consecutive spans of one link (emphasis inside it) share its id.
        let mut links: Vec<Option<usize>> = Vec::with_capacity(spans.len());
        for (index, span) in spans.iter().enumerate() {
            let id = span.link.as_ref().map(|uri| match index.checked_sub(1) {
                Some(previous) if spans[previous].link.as_ref() == Some(uri) => {
                    links[previous].unwrap_or(index)
                }
                _ => index,
            });
            links.push(id);
        }
        *runs = Runs::collect(styled.iter().zip(links), cascade);
        runs.source = Some(Source {
            spans,
            style_link: self.style_link,
        });
        true
    }

    fn click(&self, index: usize) -> Option<Message> {
        let spans = self.text.spans(self.style.clone(), None);
        let uri = spans.get(index)?.link.clone()?;
        Some((self.on_link_click)(uri))
    }
}

fn unlink<'a, Link>(span: text::Span<'a, Link>) -> text::Span<'a> {
    text::Span {
        text: span.text,
        size: span.size,
        line_height: span.line_height,
        font: span.font,
        color: span.color,
        link: None,
        highlight: span.highlight,
        padding: span.padding,
        underline: span.underline,
        strikethrough: span.strikethrough,
        letter_spacing: span.letter_spacing,
        font_features: span.font_features,
        font_variations: span.font_variations,
    }
}
