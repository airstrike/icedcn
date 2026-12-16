//! Empty-state component slots.
//!
//! A centered empty state with optional media, a title, a description, and trailing content.
//!
//! # Example
//!
//! ```ignore
//! use icedcn::widget::empty;
//!
//! empty::empty()
//!     .media(empty::media(icon::folder_code()).style(empty::Icon))
//!     .title("No Projects Yet")
//!     .description("You haven't created any projects yet.")
//! ```
//!
//! # Variants
//!
//! Use `.style(empty::Icon)` to frame an icon in the media slot.

use iced_core::Length::Fill;
use iced_core::Padding;
use iced_core::alignment::{Horizontal, Vertical};
use iced_core::text::LineHeight;
use iced_widget::Widget;
use iced_widget::{Renderer, Space};
use icedcn_core::theme::container::Style;
use icedcn_core::theme::media::Frame;
use icedcn_core::{Border, Gap, Theme, radius};

use crate::compose::{Compose, Inherited, View};
use crate::{Size, text};

pub use icedcn_core::theme::empty::Icon;

/// Empty-state root.
pub struct Empty<M = Space, T = &'static str, D = &'static str, C = Space> {
    media: Option<M>,
    title: Option<T>,
    description: Option<D>,
    content: Option<C>,
    padding: Padding,
}

/// Create an empty-state root.
pub fn empty() -> Empty {
    Empty {
        media: None,
        title: None,
        description: None,
        content: None,
        padding: Padding::new(24.0),
    }
}

impl<M, T, D, C> Empty<M, T, D, C> {
    /// Set the media slot.
    pub fn media<U>(self, media: U) -> Empty<U, T, D, C> {
        Empty {
            media: Some(media),
            title: self.title,
            description: self.description,
            content: self.content,
            padding: self.padding,
        }
    }

    /// Set the title slot.
    pub fn title<U>(self, title: U) -> Empty<M, U, D, C> {
        Empty {
            media: self.media,
            title: Some(title),
            description: self.description,
            content: self.content,
            padding: self.padding,
        }
    }

    /// Set the description slot.
    pub fn description<U>(self, description: U) -> Empty<M, T, U, C> {
        Empty {
            media: self.media,
            title: self.title,
            description: Some(description),
            content: self.content,
            padding: self.padding,
        }
    }

    /// Set the content slot.
    pub fn content<U>(self, content: U) -> Empty<M, T, D, U> {
        Empty {
            media: self.media,
            title: self.title,
            description: self.description,
            content: Some(content),
            padding: self.padding,
        }
    }

    /// Change the padding around the empty state.
    pub fn padding(mut self, padding: impl Into<icedcn_core::Padding>) -> Self {
        let padding: icedcn_core::Padding = padding.into();
        self.padding = padding.into();
        self
    }
}

crate::compose::from_slots!([
    M: Into<View<'a, Message>>,
    T: IntoTitle<'a, Message>,
    D: IntoDescription<'a, Message>,
    C: Into<View<'a, Message>>
] Empty<M, T, D, C>, |widget| Empty {
        media: widget.media.map(Into::into),
        title: widget.title.map(IntoTitle::into_title),
        description: widget.description.map(IntoDescription::into_description),
        content: widget.content.map(Into::into),
        padding: widget.padding,
});

impl<'a, Message: 'a> Compose<Message>
    for Empty<View<'a, Message>, View<'a, Message>, View<'a, Message>, View<'a, Message>>
{
    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Empty {
            media,
            title,
            description,
            content,
            padding,
        } = *self;

        let mut body = iced_widget::Column::new()
            .spacing(Gap::G4)
            .align_x(Horizontal::Center)
            .width(Fill);

        if let Some(media) = media {
            body = body.push(media.compose());
        }

        if title.is_some() || description.is_some() {
            body = body.push(header(title, description));
        }

        if let Some(content) = content {
            let element: iced_core::Element<'a, Message, Theme, Renderer> =
                iced_widget::container(content.compose())
                    .center_x(Fill.max(384.0))
                    .boxed();
            body = body.push(element);
        }

        iced_widget::container(body)
            .padding(padding)
            .width(Fill)
            .center_y(Fill)
            .style(|theme| empty_style(theme).into())
            .boxed()
    }
}

/// Empty media slot.
pub struct Media<W> {
    content: W,
    frame: Option<Frame>,
}

/// Create an unframed empty media slot.
pub fn media<W>(content: W) -> Media<W> {
    Media {
        content,
        frame: None,
    }
}

impl<W> Media<W> {
    /// Set the media style: `empty::Icon` puts the content on a muted tile.
    pub fn style(mut self, frame: impl Into<Frame>) -> Self {
        self.frame = Some(frame.into());
        self
    }
}

crate::compose::from_child!(Media { frame });

impl<Message, W: Compose<Message>> Compose<Message> for Media<W> {
    fn inherit(&mut self, from: &Inherited) {
        self.content.inherit(from);
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        let Media { mut content, frame } = *self;

        // A framed tile sizes its icon (`[&_svg:not([class*='size-'])]:size-4`).
        if frame.as_ref().is_some_and(|frame| frame.tile().is_some()) {
            content.inherit(&Inherited::default().with_size(Size::Default));
        }

        let mut inner = iced_widget::container(Box::new(content).compose())
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center);

        if let Some(frame) = frame {
            if let Some(tile) = frame.tile() {
                inner = inner.width(tile).height(tile);
            }

            let paint: iced_widget::container::StyleFn<'_, Theme> = frame.paint().into();
            inner = inner.clip(frame.clip()).style(paint);
        }

        iced_widget::container(inner)
            .padding(Padding {
                bottom: 8.0,
                ..Padding::ZERO
            })
            .boxed()
    }
}

/// Convert a value into an empty title.
pub trait IntoTitle<'a, Message> {
    fn into_title(self) -> View<'a, Message>;
}

impl<'a, 's: 'a, Message: 'a> IntoTitle<'a, Message> for &'s str {
    fn into_title(self) -> View<'a, Message> {
        title(self).into()
    }
}

impl<'a, Message: 'a> IntoTitle<'a, Message> for String {
    fn into_title(self) -> View<'a, Message> {
        title(self).into()
    }
}

impl<'a, Message: 'a> IntoTitle<'a, Message> for text::Text<'a> {
    fn into_title(self) -> View<'a, Message> {
        self.into()
    }
}

impl<'a, Message: 'a> IntoTitle<'a, Message> for View<'a, Message> {
    fn into_title(self) -> View<'a, Message> {
        self
    }
}

/// Convert a value into an empty description.
pub trait IntoDescription<'a, Message> {
    fn into_description(self) -> View<'a, Message>;
}

impl<'a, 's: 'a, Message: 'a> IntoDescription<'a, Message> for &'s str {
    fn into_description(self) -> View<'a, Message> {
        description(self).into()
    }
}

impl<'a, Message: 'a> IntoDescription<'a, Message> for String {
    fn into_description(self) -> View<'a, Message> {
        description(self).into()
    }
}

impl<'a, Message: 'a> IntoDescription<'a, Message> for text::Text<'a> {
    fn into_description(self) -> View<'a, Message> {
        self.into()
    }
}

impl<'a, Message: 'a> IntoDescription<'a, Message> for View<'a, Message> {
    fn into_description(self) -> View<'a, Message> {
        self
    }
}

/// Empty title typography.
pub fn title<'a>(content: impl iced_core::text::IntoFragment<'a>) -> text::Text<'a> {
    text::small(content).medium().letter_spacing(-0.025)
}

/// Empty description typography.
pub fn description<'a>(content: impl iced_core::text::IntoFragment<'a>) -> text::Text<'a> {
    text::muted(content).line_height(LineHeight::Relative(1.625))
}

fn header<'a, Message: 'a>(
    title: Option<View<'a, Message>>,
    description: Option<View<'a, Message>>,
) -> iced_core::Element<'a, Message, Theme, Renderer> {
    let mut column = iced_widget::Column::new()
        .spacing(Gap::G2)
        .align_x(Horizontal::Center)
        .width(Fill);

    if let Some(title) = title {
        column = column.push(title.compose());
    }
    if let Some(description) = description {
        column = column.push(description.compose());
    }

    iced_widget::container(column)
        .center_x(Fill.max(384.0))
        .boxed()
}

fn empty_style(theme: &Theme) -> Style {
    Style {
        border: Border {
            radius: theme.card_radius(radius::XL).into(),
            ..Border::default()
        },
        ..Style::default()
    }
}
