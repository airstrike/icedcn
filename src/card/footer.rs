//! The card footer.

use iced_core::Length::Fill;
use iced_core::Pixels;
use iced_widget::Widget;

use super::Element;
use crate::Gap;
use crate::Theme;
use crate::core::{Border, Radius};
use crate::radius;
use crate::theme::container::Style;
use crate::widget::rule;
use crate::widget::{self, Compose, Inherited, View};

/// A Card footer that receives its inset before composing its controls.
pub struct Footer<W> {
    child: W,
    spacing: Option<f32>,
    inherited: Inherited,
}

/// Card footer section with a top border and Nova's muted surface.
pub fn footer<W>(child: W) -> Footer<W> {
    Footer {
        child,
        spacing: None,
        inherited: Inherited::default(),
    }
}

impl<W> Footer<W> {
    /// Set an explicit inset overriding the root's spacing.
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = Some(spacing.into().0.max(0.0));
        self
    }
}

impl<Message, W: Compose<Message>> Compose<Message> for Footer<W> {
    fn has_card_footer(&self) -> bool {
        true
    }

    fn inherit(&mut self, from: &Inherited) {
        self.inherited = self.inherited.or(*from);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message>
    where
        Self: 'b,
        Message: 'b,
    {
        let Footer {
            mut child,
            spacing,
            inherited,
        } = *self;
        let spacing = spacing.or(inherited.card_spacing()).unwrap_or(16.0);
        child.inherit(&inherited.without_card_gap());
        let line: Element<'b, Message> = rule::horizontal(1).style(footer_rule_style()).boxed();
        let body = widget::container(child)
            .padding(spacing)
            .width(Fill)
            .style(footer_style);
        widget::column![line, Box::new(body).compose()]
            .spacing(0)
            .width(Fill)
            .into()
    }
}

impl<'a, Message: 'a, W: Into<View<'a, Message>>> From<Footer<W>> for View<'a, Message> {
    fn from(widget: Footer<W>) -> Self {
        Self::new(Footer {
            child: widget.child.into(),
            spacing: widget.spacing,
            inherited: widget.inherited,
        })
    }
}

impl<'a, Message: 'a, W: Into<View<'a, Message>>> From<Footer<W>> for Element<'a, Message> {
    fn from(widget: Footer<W>) -> Self {
        View::from(widget).compose()
    }
}

/// A footer with an eight-pixel gap between controls.
pub fn row<W>(children: impl IntoIterator<Item = W>) -> Footer<widget::Row<W>> {
    footer(widget::row(children).spacing(Gap::G2))
}

fn footer_style(theme: &Theme) -> Style {
    Style {
        background: Some(theme.muted.base.alpha(0.50).into()),
        border: Border {
            radius: Radius {
                bottom_right: theme.card_radius(radius::XL),
                bottom_left: theme.card_radius(radius::XL),
                ..Radius::default()
            },
            ..Border::default()
        },
        ..Style::default()
    }
}

fn footer_rule_style() -> rule::StyleFn<'static, Theme> {
    Box::new(|theme| rule::Style {
        background: theme.neutral.border.into(),
        ..rule::Style::default()
    })
}
