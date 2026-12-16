//! Page navigation. Pass links and other items to [`pagination`] to build a centered row. The
//! active page uses an outline.
//!
//! # Example
//!
//! ```ignore
//! use icedcn::widget::pagination;
//!
//! pagination![
//!     pagination::previous().on_press(Message::Previous),
//!     pagination::link("1").on_press(Message::Page(1)),
//!     pagination::link("2").active(true),
//!     pagination::link("3").on_press(Message::Page(3)),
//!     pagination::ellipsis(),
//!     pagination::next().on_press(Message::Next),
//! ]
//! ```
//!
//! The previous and next chevrons and the ellipsis default to Unicode
//! glyphs (`‹`, `›`, `…`); the widget crate carries no icon font, so pass a
//! lucide icon with `.icon(..)` for parity.

use iced_core::Length::Fill;
use iced_core::alignment::{Horizontal, Vertical};
use iced_core::{Alignment, Length};
use iced_widget::{Renderer, Space};
use icedcn_core::Theme;

use crate::button;
use crate::compose::{Compose, View};
use crate::row::Row;
use crate::text::{self, Text};

/// A row of page links, centered in the available width.
pub struct Pagination<W> {
    items: Vec<W>,
    width: Length,
}

/// Create a [`Pagination`] from its items, in order.
pub fn pagination<W>(items: impl IntoIterator<Item = W>) -> Pagination<W> {
    Pagination {
        items: items.into_iter().collect(),
        width: Fill,
    }
}

impl<W> Pagination<W> {
    /// Set the width of the navigation landmark. Defaults to filling its parent.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

impl<'a, Message: 'a> Compose<Message> for Pagination<View<'a, Message>> {
    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        // `mx-auto flex w-full justify-center` around `flex items-center gap-0.5`.
        crate::container(
            Row::with_children(self.items)
                .spacing(2)
                .align_y(Alignment::Center),
        )
        .width(self.width)
        .align_x(Horizontal::Center)
        .into()
    }
}

/// A page number: a square ghost button, outlined while it is the current
/// page (`PaginationLink`).
pub struct Link<Message, W> {
    content: W,
    is_active: bool,
    on_press: Option<Message>,
}

/// Create a [`Link`] showing `content`.
pub fn link<Message, W>(content: W) -> Link<Message, W> {
    Link {
        content,
        is_active: false,
        on_press: None,
    }
}

impl<Message, W> Link<Message, W> {
    /// Mark the link as the current page (`isActive`).
    pub fn active(mut self, active: bool) -> Self {
        self.is_active = active;
        self
    }

    /// Publish `message` when the link is pressed.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }
}

impl<'a, Message: Clone + 'a> Compose<Message> for Link<Message, View<'a, Message>> {
    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let button = button::button(self.content).square();
        let button = if self.is_active {
            button.style(button::Outline)
        } else {
            button.style(button::Ghost)
        };

        button.on_press_maybe(self.on_press).into()
    }
}

/// Which way a [`Step`] goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Previous,
    Next,
}

/// A "Previous" or "Next" ghost button with its chevron
/// (`PaginationPrevious`, `PaginationNext`).
pub struct Step<Message, L = &'static str, I = Space> {
    direction: Direction,
    label: L,
    icon: Option<I>,
    on_press: Option<Message>,
}

/// Create the "Previous" [`Step`].
pub fn previous<Message>() -> Step<Message> {
    Step {
        direction: Direction::Previous,
        label: "Previous",
        icon: None,
        on_press: None,
    }
}

/// Create the "Next" [`Step`].
pub fn next<Message>() -> Step<Message> {
    Step {
        direction: Direction::Next,
        label: "Next",
        icon: None,
        on_press: None,
    }
}

impl<Message, L, I> Step<Message, L, I> {
    /// Replace the navigation label.
    pub fn label<W>(self, label: W) -> Step<Message, W, I> {
        Step {
            direction: self.direction,
            label,
            icon: self.icon,
            on_press: self.on_press,
        }
    }
    /// Replace the chevron glyph.
    pub fn icon<W>(self, icon: W) -> Step<Message, L, W> {
        Step {
            direction: self.direction,
            label: self.label,
            icon: Some(icon),
            on_press: self.on_press,
        }
    }
    /// Publish `message` when the step is pressed.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }
}

impl<'a, Message: Clone + 'a> Compose<Message>
    for Step<Message, View<'a, Message>, View<'a, Message>>
{
    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Step {
            direction,
            label,
            icon,
            on_press,
        } = *self;

        let icon = icon.unwrap_or_else(|| {
            let glyph = match direction {
                Direction::Previous => "\u{2039}",
                Direction::Next => "\u{203A}",
            };
            Text::new(glyph).size(text::size::BASE).into()
        });

        let children = match direction {
            Direction::Previous => [icon, label],
            Direction::Next => [label, icon],
        };

        button::button(Row::with_children(children))
            .style(button::Ghost)
            .on_press_maybe(on_press)
            .into()
    }
}

/// A 32px "more pages" marker (`PaginationEllipsis`).
pub struct Ellipsis<I = Space> {
    icon: Option<I>,
}

/// Create an [`Ellipsis`].
pub fn ellipsis() -> Ellipsis {
    Ellipsis { icon: None }
}

impl<I> Ellipsis<I> {
    /// Replace the `…` glyph, typically with lucide's `ellipsis` icon.
    pub fn icon<W>(self, icon: W) -> Ellipsis<W> {
        Ellipsis { icon: Some(icon) }
    }
}

impl<'a, Message: 'a> Compose<Message> for Ellipsis<View<'a, Message>> {
    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let icon = self
            .icon
            .unwrap_or_else(|| Text::new("\u{2026}").size(text::size::SM).into());

        // `flex size-8 items-center justify-center`.
        crate::container(icon)
            .width(32)
            .height(32)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .into()
    }
}

/// Combine children of different types in one pagination.

#[macro_export]
macro_rules! pagination {
    () => { $crate::pagination::<$crate::View<'_, _>>([]) };
    ($($child:expr),+ $(,)?) => {
        $crate::pagination([$($crate::View::from($child)),+])
    };
}

crate::compose::from_list!(Pagination { items, width });
crate::compose::from_slots!([W; Clone] Link<Message, W>, |widget| Link {
    content: widget.content.into(),
    is_active: widget.is_active,
    on_press: widget.on_press,
});
crate::compose::from_slots!([L, I; Clone] Step<Message, L, I>, |widget| Step {
    direction: widget.direction,
    label: widget.label.into(),
    icon: widget.icon.map(Into::into),
    on_press: widget.on_press,
});
crate::compose::from_slots!([I] Ellipsis<I>, |widget| Ellipsis {
    icon: widget.icon.map(Into::into),
});
