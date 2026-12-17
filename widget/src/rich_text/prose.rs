//! Markdown paragraphs styled as icedcn spans during layout.
use super::{Content, RichText, Runs, Span};
use crate::core::{Font, Length, Widget, font, text};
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
    fn prepare(&self, font: Font, runs: &mut Runs) -> bool {
        let spans = self.text.spans(self.style.clone(), None);
        if runs.source.as_ref().is_some_and(|old| {
            Arc::ptr_eq(&spans, &old.spans) && std::ptr::fn_addr_eq(old.style_link, self.style_link)
        }) {
            return false;
        }
        let styled = spans.iter().cloned().map(|run| {
            let mut span = Span::new(run);
            if span.run.link.is_some() {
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
        *runs = Runs::collect(styled, font);
        runs.source = Some(Source {
            spans,
            style_link: self.style_link,
        });
        true
    }

    fn click(&self, uri: &str) -> Option<Message> {
        Some((self.on_link_click)(uri.to_owned()))
    }
}
