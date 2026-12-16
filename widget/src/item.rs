//! Item component slots.
//!
//! Compose compact rows or muted panels from media, content, and actions.
//!
//! # Example
//!
//! ```ignore
//! use icedcn::widget::item;
//!
//! item![
//!     item::media(icon::badge_check()).style(item::Icon),
//!     item::content([item::title("Your profile has been verified.")]),
//! ]
//! .style(item::Outline)
//! ```
//!
//! # Variants
//!
//! Apply `.style(item::Outline)` or `.style(item::Muted)` to an item. Its media can use
//! `item::Icon` or `item::Image`.

use crate::Row;
use crate::button::widget::{self, Button, Status};
use iced_core::Length::{self, Fill};
use iced_core::alignment::{Horizontal, Vertical};
use iced_core::mouse::Interaction;
use iced_core::text::LineHeight;
use iced_core::{Alignment, Padding};
use iced_widget::Renderer;
use iced_widget::Widget;
use icedcn_core::theme::container::Spec;
use icedcn_core::theme::media::Frame;
use icedcn_core::{Gap, Orientation, Theme};

use crate::compose::{Compose, Inherited, View};
use crate::text;

pub use icedcn_core::theme::item::{Default, Icon, Image, Muted, Outline};

/// Item sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size {
    #[default]
    Default,
    Sm,
    Xs,
}

/// Item root.
pub struct Item<W> {
    children: Vec<W>,
    style: Spec,
    size: Size,
    orientation: Orientation,
}

impl<W> Item<W> {
    fn layout<'a, Message: 'a>(self) -> (iced_core::Element<'a, Message, Theme, Renderer>, Padding)
    where
        W: Into<View<'a, Message>>,
    {
        let Item {
            children,
            style: _,
            size,
            orientation,
        } = self;

        let spacing = match size {
            Size::Xs => Gap::G2,
            Size::Default | Size::Sm => Gap(10.0),
        };

        let padding = match size {
            Size::Xs => Padding {
                top: 8.0,
                bottom: 8.0,
                left: 10.0,
                right: 10.0,
            },
            Size::Default | Size::Sm => Padding {
                top: 10.0,
                bottom: 10.0,
                left: 12.0,
                right: 12.0,
            },
        };

        let elements: Vec<iced_core::Element<'a, Message, Theme, Renderer>> = children
            .into_iter()
            .map(|child| child.into().compose())
            .collect();

        let content: iced_core::Element<'a, Message, Theme, Renderer> = match orientation {
            Orientation::Horizontal => iced_widget::Row::with_children(elements)
                .spacing(spacing)
                .align_y(Alignment::Center)
                .width(Fill)
                .boxed(),
            Orientation::Vertical => iced_widget::Column::with_children(elements)
                .spacing(spacing)
                .width(Fill)
                .boxed(),
        };

        (content, padding)
    }
}

/// Create an item from children.
pub fn item<W>(children: impl IntoIterator<Item = W>) -> Item<W> {
    Item {
        children: children.into_iter().collect(),
        style: Default.into(),
        size: Size::Default,
        orientation: Orientation::Horizontal,
    }
}

impl<W> Item<W> {
    /// Set the style: a variant (`item::Outline`, `item::Muted`) or a
    /// tweaked `Spec`.
    pub fn style(mut self, style: impl Into<Spec>) -> Self {
        self.style = style.into();
        self
    }

    /// Set the item size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Set row vs column layout.
    pub fn orientation(mut self, orientation: impl Into<Orientation>) -> Self {
        self.orientation = orientation.into();
        self
    }
}

impl<W> Item<W> {
    /// Make the entire row an activatable link with a hover and keyboard focus surface.
    pub fn on_press<'a, Message: Clone + 'a>(self, message: Message) -> View<'a, Message>
    where
        W: Into<View<'a, Message>>,
    {
        let spec = self.style.clone();
        let (content, padding) = self.layout();
        let paint: widget::StyleFn<'a, Theme> = Box::new(move |theme, status| {
            let mut surface = spec.resolve(theme);
            if matches!(
                status,
                Status::Hovered | Status::Pressed | Status::Focused { is_hovered: true }
            ) {
                surface.background = Some(theme.muted.base.alpha(0.5).into());
            }
            if matches!(status, Status::Focused { .. }) {
                surface.border.color = theme.neutral.ring;
                surface.border.width = 2.0;
            }
            widget::Style {
                background: surface.background.map(Into::into),
                text_color: theme.neutral.foreground.into(),
                border: surface.border.into(),
                ring: None,
                shadow: surface.shadow.into(),
                snap: surface.snap,
            }
        });
        View::from(
            Button::new(content)
                .width(Fill)
                .padding(padding)
                .style(paint)
                .translate(false)
                .interaction(Interaction::Pointer)
                .on_press(message)
                .boxed(),
        )
    }
}

crate::compose::from_list!(Item {
    children,
    style,
    size,
    orientation
});

impl<'a, Message: 'a> Compose<Message> for Item<View<'a, Message>> {
    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let style = self.style.clone();
        let (content, padding) = self.layout();
        crate::container(content)
            .padding(padding)
            .width(Fill)
            .style(style)
            .into()
    }
}

/// Item content slot.
pub struct Content<W> {
    children: Vec<W>,
    spacing: f32,
    width: Length,
}

/// Create an item content slot.
pub fn content<W>(children: impl IntoIterator<Item = W>) -> Content<W> {
    Content {
        children: children.into_iter().collect(),
        spacing: 4.0,
        width: Fill,
    }
}

impl<W> Content<W> {
    /// Set slot spacing.
    pub fn spacing(mut self, spacing: impl Into<iced_core::Pixels>) -> Self {
        self.spacing = spacing.into().0;
        self
    }

    /// Set slot width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

crate::compose::from_list!(Content {
    children,
    spacing,
    width
});

impl<'a, Message: 'a> Compose<Message> for Content<View<'a, Message>> {
    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Content {
            children,
            spacing,
            width,
        } = *self;

        let elements: Vec<iced_core::Element<'a, Message, Theme, Renderer>> =
            children.into_iter().map(View::compose).collect();

        iced_widget::Column::with_children(elements)
            .spacing(spacing)
            .width(width)
            .boxed()
    }
}

/// Item title typography.
pub fn title<'a>(content: impl iced_core::text::IntoFragment<'a>) -> text::Text<'a> {
    text::small(content)
        .medium()
        .line_height(LineHeight::Relative(1.375))
}

/// Item description typography.
pub fn description<'a>(content: impl iced_core::text::IntoFragment<'a>) -> text::Text<'a> {
    text::muted(content).line_height(LineHeight::Relative(1.5))
}

/// Item media slot.
pub struct Media<W> {
    content: W,
    frame: Option<Frame>,
}

/// Create an unframed item media slot.
pub fn media<W>(content: W) -> Media<W> {
    Media {
        content,
        frame: None,
    }
}

impl<W> Media<W> {
    /// Set the media style: `item::Icon` or `item::Image`.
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
        let Media { content, frame } = *self;
        let mut container = crate::container(content)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center);

        if let Some(frame) = frame {
            if let Some(tile) = frame.tile() {
                container = container.width(tile).height(tile);
            }
            container = container.clip(frame.clip()).style(frame.paint());
        }

        Box::new(container).compose()
    }
}

/// Item actions row.
pub fn actions<W>(children: impl IntoIterator<Item = W>) -> Row<W> {
    Row::with_children(children)
        .spacing(Gap::G2)
        .align_y(Alignment::Center)
}

/// Item header row.
pub fn header<W>(children: impl IntoIterator<Item = W>) -> Row<W> {
    actions(children).width(Fill)
}

/// Item footer row.
pub fn footer<W>(children: impl IntoIterator<Item = W>) -> Row<W> {
    actions(children).width(Fill)
}

/// Combine children of different types in one item.

#[macro_export]
macro_rules! item {
    () => { $crate::item::item::<$crate::View<'_, _>>([]) };
    ($($child:expr),+ $(,)?) => {
        $crate::item::item([$($crate::View::from($child)),+])
    };
}

/// Combine children of different types in one content.
#[doc(hidden)]
#[macro_export]
macro_rules! __item_content {
    () => { $crate::item::content::<$crate::View<'_, _>>([]) };
    ($($child:expr),+ $(,)?) => {
        $crate::item::content([$($crate::View::from($child)),+])
    };
}
pub use crate::__item_content as content;
