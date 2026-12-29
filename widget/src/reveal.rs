//! A small floating surface shown while the pointer is over its trigger.
//!
//! The surface sits on one of the trigger's edges, by default straddling
//! its top-right corner, and fades in when the pointer enters the trigger
//! and out once it has left both the trigger and the surface, on nova's
//! popover timing. It suits a card's hover actions: it floats over the
//! card's title instead of taking room inside it.
//!
//! ```ignore
//! use icedcn::widget::{button, reveal, row};
//!
//! reveal(card, row![button("Edit"), button("Share")])
//! ```

use std::time::Duration;

use iced_core::{Element, Pixels};
use iced_widget::{Renderer, Widget, anchored};
use icedcn_core::theme::container::Style;
use icedcn_core::theme::popover;
use icedcn_core::{Padding, Theme};

use crate::compose::{Compose, Inherited, View};
use crate::container::Container;
use crate::tooltip::interaction::{Interaction, Mode};

pub use iced_widget::anchored::{Align, Side};

/// A trigger whose floating surface fades in while it is hovered.
pub struct Reveal<T, C> {
    trigger: T,
    content: C,
    position: anchored::Position,
    padding: Padding,
    style: fn(&Theme) -> Style,
}

/// Create a [`Reveal`] floating `content` over `trigger`'s top-right
/// corner while `trigger` is hovered.
pub fn reveal<T, C>(trigger: T, content: C) -> Reveal<T, C> {
    Reveal {
        trigger,
        content,
        // Straddle the top edge rather than flip below the trigger.
        position: anchored::Position::new(Side::Top)
            .align(Align::End)
            .flip(false),
        padding: 2.into(),
        style: popover::content,
    }
}

impl<T, C> Reveal<T, C> {
    /// Set the trigger edge the surface sits on (`Top` by default).
    pub fn side(mut self, side: Side) -> Self {
        self.position = self.position.side(side);
        self
    }

    /// Set how the surface lines up along that edge (`End` by default).
    pub fn align(mut self, align: Align) -> Self {
        self.position = self.position.align(align);
        self
    }

    /// Set the gap between the trigger's edge and the surface. A negative
    /// gap moves the surface over the trigger, so it straddles the edge.
    pub fn side_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.position = self.position.offset(offset);
        self
    }

    /// Allow the surface to move to the opposite edge when it does not
    /// fit on its preferred side. Off by default for straddling surfaces.
    pub fn flip(mut self, flip: bool) -> Self {
        self.position = self.position.flip(flip);
        self
    }

    /// Set how far the surface sits in from the aligned end.
    pub fn align_offset(mut self, offset: impl Into<Pixels>) -> Self {
        self.position = self.position.align_offset(offset);
        self
    }

    /// Space between the surface's edge and its content (2px by default).
    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Set the surface's appearance (nova's popover by default).
    pub fn style(mut self, style: fn(&Theme) -> Style) -> Self {
        self.style = style;
        self
    }
}

impl<Message, T: Compose<Message>, C: Compose<Message>> Compose<Message> for Reveal<T, C> {
    fn inherit(&mut self, from: &Inherited) {
        self.trigger.inherit(from);
        self.content.inherit(from);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        let Reveal {
            trigger,
            content,
            position,
            padding,
            style,
        } = *self;
        let panel = Container::new(content).padding(padding).style(style);
        Interaction::new(
            Box::new(trigger).compose(),
            Box::new(panel).compose(),
            position,
            (Duration::ZERO, Duration::ZERO),
            Mode::Reveal,
            None,
            None,
        )
        .boxed()
    }
}

impl<'a, Message: 'a, T, C> From<Reveal<T, C>> for View<'a, Message>
where
    T: Into<View<'a, Message>>,
    C: Into<View<'a, Message>>,
{
    fn from(reveal: Reveal<T, C>) -> Self {
        View::new(Reveal {
            trigger: reveal.trigger.into(),
            content: reveal.content.into(),
            position: reveal.position,
            padding: reveal.padding,
            style: reveal.style,
        })
    }
}
impl<'a, Message: 'a, T, C> From<Reveal<T, C>> for Element<'a, Message, Theme, Renderer>
where
    T: Into<View<'a, Message>>,
    C: Into<View<'a, Message>>,
{
    fn from(reveal: Reveal<T, C>) -> Self {
        View::from(reveal).compose()
    }
}
