//! Corner badge content and the surface it sits on.

use iced_widget::Space;
use icedcn_core::theme::avatar::badge_style;
use icedcn_core::theme::container::{Style, StyleFn};
use icedcn_core::{Color, Theme};

use crate::compose::View;
use crate::text;

/// Content at an avatar's bottom right, with its own surface style.
///
/// Pass it to [`Avatar::badge`](super::Avatar::badge). Compose-aware content
/// inherits an 8px size; explicitly size stock iced icons to 8px. Small
/// avatars hide the content but keep their presence dot.
pub struct Badge<'a, W = Space> {
    pub(super) content: W,
    pub(super) style: StyleFn<'a, Theme>,
}

/// Wrap badge content so its surface can be styled with [`Badge::style`].
pub fn badge<'a, W>(content: W) -> Badge<'a, W> {
    Badge {
        content,
        style: Box::new(|theme| {
            let mut style = badge_style(theme);
            style.border.width = 0.0;
            style
        }),
    }
}

impl<'a, W> Badge<'a, W> {
    /// Customize the badge surface and text color, keeping its outer ring.
    pub fn style(mut self, style: impl Fn(&Theme) -> Style + 'a) -> Self {
        self.style = Box::new(style);
        self
    }

    pub(crate) fn map<U>(self, content: impl FnOnce(W) -> U) -> Badge<'a, U> {
        Badge {
            content: content(self.content),
            style: self.style,
        }
    }
}

impl From<Space> for Badge<'_, Space> {
    fn from(content: Space) -> Self {
        badge(content)
    }
}

impl<'t> From<iced_widget::Text<'t, Theme>> for Badge<'_, iced_widget::Text<'t, Theme>> {
    fn from(content: iced_widget::Text<'t, Theme>) -> Self {
        badge(content)
    }
}

impl<'t> From<text::Text<'t>> for Badge<'_, text::Text<'t>> {
    fn from(content: text::Text<'t>) -> Self {
        badge(content)
    }
}

impl<'v, Message> From<View<'v, Message>> for Badge<'_, View<'v, Message>> {
    fn from(content: View<'v, Message>) -> Self {
        badge(content)
    }
}

/// Empty badge content for a presence dot.
pub fn dot() -> Space {
    Space::new()
}

/// Green presence indicator, with a darker fill in dark themes.
pub fn presence(theme: &Theme) -> Style {
    let mut style = badge_style(theme);
    style.background = Some(
        Color::from_srgb(if theme.neutral.is_dark {
            iced_core::Color::from_rgb8(1, 102, 48)
        } else {
            iced_core::Color::from_rgb8(0, 166, 62)
        })
        .into(),
    );
    style.border.width = 0.0;
    style
}
