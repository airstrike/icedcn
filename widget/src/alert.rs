//! Alert component
//!
//! A callout box with optional icon, title, description, and an
//! optional top-right action (typically a button).
//!
//! # Example
//!
//! ```ignore
//! use icedcn::widget::alert;
//!
//! alert()
//!     .icon(icon::terminal())
//!     .title("Heads up!")
//!     .description("You can add components to your app using the cli.")
//!
//! alert()
//!     .icon(icon::circle_alert())
//!     .title("Payment failed")
//!     .description("Your payment could not be processed.")
//!     .style(alert::Destructive)
//! ```
//!
//! # Variants
//!
//! Pass `alert::Destructive` to `.style(..)` for an error alert.

use iced_core::alignment::{Horizontal, Vertical};
use iced_core::text::{IntoFragment, Wrapping};
use iced_core::{Font, Length::*, Padding, Pixels};
use iced_widget::Widget;
use iced_widget::text::{Style, StyleFn};
use iced_widget::{Renderer, Space};
use icedcn_core::Theme;

use crate::Size;
use crate::compose::{Compose, Inherited, View};
use crate::text;

pub use icedcn_core::theme::alert::{Default, Destructive, Spec};

/// A callout box with optional icon, title, description, and action.
pub struct Alert<'a, I = Space, A = Space> {
    icon: Option<I>,
    title: Option<text::Text<'a>>,
    description: Option<text::Text<'a>>,
    title_size: Size,
    description_size: Size,
    description_wrapping: Wrapping,
    description_font: Option<Font>,
    action: Option<A>,
    style: Spec,
    max_width: f32,
}

/// Create an [`Alert`] with the default style.
pub fn alert<'a>() -> Alert<'a> {
    Alert {
        icon: None,
        title: None,
        description: None,
        title_size: text::size::SM,
        description_size: text::size::SM,
        description_wrapping: Wrapping::Word,
        description_font: None,
        action: None,
        style: Default.into(),
        max_width: f32::INFINITY,
    }
}

impl<'a, I, A> Alert<'a, I, A> {
    /// Set the icon element.
    pub fn icon<U>(self, icon: U) -> Alert<'a, U, A> {
        Alert {
            icon: Some(icon),
            title: self.title,
            description: self.description,
            title_size: self.title_size,
            description_size: self.description_size,
            description_wrapping: self.description_wrapping,
            description_font: self.description_font,
            action: self.action,
            style: self.style,
            max_width: self.max_width,
        }
    }

    /// Set the medium-weight title text.
    pub fn title(mut self, title: impl IntoFragment<'a>) -> Self {
        self.title = Some(text::Text::new(title).size(self.title_size).medium());
        self
    }

    /// Set the title's text size and leading. Defaults to `text-sm`.
    pub fn title_size(mut self, size: impl Into<Size>) -> Self {
        self.title_size = size.into();
        self.title = self.title.map(|title| title.size(self.title_size));
        self
    }

    /// Set the description text, rendered in the style's description color.
    pub fn description(mut self, description: impl IntoFragment<'a>) -> Self {
        self.description = Some(text::Text::new(description).size(self.description_size));
        self
    }

    /// Set the description's text size and leading. Defaults to `text-sm`.
    pub fn description_size(mut self, size: impl Into<Size>) -> Self {
        self.description_size = size.into();
        self.description = self
            .description
            .map(|text| text.size(self.description_size));
        self
    }

    /// Set description wrapping. Defaults to word wrapping within the
    /// available width.
    pub fn description_wrapping(mut self, wrapping: Wrapping) -> Self {
        self.description_wrapping = wrapping;
        self
    }

    /// Set the description font, e.g. `Font::MONOSPACE` for compiler output.
    pub fn description_font(mut self, font: impl Into<Font>) -> Self {
        self.description_font = Some(font.into());
        self
    }

    /// Add an action element (typically a button) shown at the top-right.
    pub fn action<U>(self, action: U) -> Alert<'a, I, U> {
        Alert {
            icon: self.icon,
            title: self.title,
            description: self.description,
            title_size: self.title_size,
            description_size: self.description_size,
            description_wrapping: self.description_wrapping,
            description_font: self.description_font,
            action: Some(action),
            style: self.style,
            max_width: self.max_width,
        }
    }

    /// Set the style: a variant (`alert::Destructive`) or a tweaked `Spec`
    /// (`alert::Destructive + bg(..)`).
    pub fn style(mut self, style: impl Into<Spec>) -> Self {
        self.style = style.into();
        self
    }

    /// Set the maximum outer width. By default the alert has no width cap.
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = max_width.into().0;
        self
    }
}

crate::compose::from_slots!([I, A] Alert<'a, I, A>, |widget| Alert {
        icon: widget.icon.map(Into::into),
        title: widget.title,
        description: widget.description,
        title_size: widget.title_size,
        description_size: widget.description_size,
        description_wrapping: widget.description_wrapping,
        description_font: widget.description_font,
        action: widget.action.map(Into::into),
        style: widget.style,
        max_width: widget.max_width,
});

impl<'a, Message: 'a> Compose<Message> for Alert<'a, View<'a, Message>, View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        if let Some(icon) = &mut self.icon {
            icon.inherit(from);
        }
        if let Some(title) = &mut self.title {
            <text::Text<'a> as Compose<Message>>::inherit(title, from);
        }
        if let Some(description) = &mut self.description {
            <text::Text<'a> as Compose<Message>>::inherit(description, from);
        }
        if let Some(action) = &mut self.action {
            action.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Alert {
            icon,
            title,
            description,
            description_wrapping,
            description_font,
            action,
            style,
            max_width,
            ..
        } = *self;

        let description = description.map(|t| {
            let style = style.clone();
            let style: StyleFn<'_, Theme> = Box::new(move |theme| Style {
                color: Some(style.description(theme).into()),
                ..Style::default()
            });
            let t = t.wrapping(description_wrapping).style(style);
            match description_font {
                Some(font) => t.font(font),
                None => t,
            }
        });

        let mut text_col: iced_widget::Column<iced_core::Element<'a, Message, Theme, Renderer>> =
            iced_widget::Column::new().spacing(2).width(Fill);
        if let Some(title) = title {
            text_col = text_col.push(title.into());
        }
        if let Some(desc) = description {
            text_col = text_col.push(desc.into());
        }

        let body: iced_core::Element<'a, Message, Theme, Renderer> = if let Some(mut icon) = icon {
            icon.inherit(&Inherited::default().with_size(Size::Custom(16.0)));
            let icon_wrapper = iced_widget::container(icon.compose()).padding(Padding {
                top: 2.0,
                ..Padding::ZERO
            });
            iced_widget::Row::new()
                .spacing(8)
                .align_y(iced_core::Alignment::Start)
                .push(icon_wrapper.boxed())
                .push(text_col.boxed())
                .boxed()
        } else {
            text_col.boxed()
        };

        let card_style: iced_widget::container::StyleFn<'_, Theme> = style.into();

        // CSS padding starts inside the 1px border; iced container padding
        // starts at the outer edge. Include that border in the content inset.
        let padding = if action.is_some() {
            Padding {
                top: 9.0,
                right: 73.0,
                bottom: 9.0,
                left: 11.0,
            }
        } else {
            Padding {
                top: 9.0,
                right: 11.0,
                bottom: 9.0,
                left: 11.0,
            }
        };

        let card = iced_widget::container(body)
            .padding(padding)
            .width(Fill)
            .style(card_style);

        let outer: iced_core::Element<'a, Message, Theme, Renderer> = match action {
            None => card.boxed(),
            Some(action) => {
                let overlay = iced_widget::container(action.compose())
                    .width(Fill)
                    .height(Fill)
                    .align_x(Horizontal::Right)
                    .align_y(Vertical::Top)
                    .padding(Padding {
                        top: 9.0,
                        right: 9.0,
                        bottom: 0.0,
                        left: 0.0,
                    });
                iced_widget::stack![card, overlay].boxed()
            }
        };

        // Self-cap the outer width when the caller set `.max_width(...)`.
        // `Fill` here is what makes the constraint bind — without it the
        // shrink-to-content behavior would ignore the cap. Skipped when
        // no cap is set so the alert keeps its natural shrink behavior.
        if max_width.is_finite() {
            iced_widget::container(outer)
                .width(Fill.max(max_width))
                .boxed()
        } else {
            outer
        }
    }
}
