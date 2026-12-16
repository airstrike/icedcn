//! Buttons at the end of the header, or floating over the content.

use iced_core::Element;
use iced_core::alignment::Vertical;
use iced_widget::Renderer;
use icedcn_core::theme::container::Style;
use icedcn_core::{Border, Theme, radius};

use super::{CopyButton, Placement};
use crate::compose::{Compose, Inherited, View};
use crate::{Button, Row, Size, container};

/// Build actions from buttons of different types.
///
/// ```ignore
/// code_block::actions![
///     button(icon::download()).style(button::Ghost).square().on_press(Message::Save),
///     code_block::copy_button(CODE),
/// ]
/// ```
#[doc(hidden)]
#[macro_export]
macro_rules! __code_block_actions {
    ($first:expr $(, $rest:expr)* $(,)?) => {
        $crate::code_block::actions($crate::View::from($first))$(.push($crate::View::from($rest)))*
    };
}

/// Buttons 4px apart. In a [`Header`](super::Header) they sit at the end; on
/// the block itself ([`CodeBlock::actions`](super::CodeBlock::actions)) they
/// float at the top end of the content and show on hover or focus, each on
/// the page background with a faint ring.
///
/// Buttons default to `Size::Xs`. A ghost button in the header is muted until
/// hovered or [`pressed`](crate::Button::pressed).
pub struct Actions<W> {
    children: Vec<W>,
    placement: Option<Placement>,
}

/// Actions holding one button.
pub fn actions<W>(child: W) -> Actions<W> {
    Actions {
        children: vec![child],
        placement: None,
    }
}

impl<W> Actions<W> {
    /// Add a button after the others.
    pub fn push(mut self, child: W) -> Self {
        self.children.push(child);
        self
    }

    pub(super) fn into_slots<'a, Message>(self) -> Actions<View<'a, Message>>
    where
        W: Into<View<'a, Message>>,
    {
        Actions {
            children: self.children.into_iter().map(Into::into).collect(),
            placement: self.placement,
        }
    }
}
impl<'a, Message: 'a> Compose<Message> for Actions<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        self.placement = self.placement.or(from.code_actions());
        for child in &mut self.children {
            child.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Self {
            children,
            placement,
        } = *self;
        let size = Inherited::default().with_size(Size::Xs);
        Row::with_children(children.into_iter().map(|mut child| {
            child.inherit(&size);
            if placement == Some(Placement::Floating) {
                container(child)
                    .style(|theme: &Theme| Style {
                        background: Some(theme.neutral.base.into()),
                        border: Border {
                            width: 1.,
                            color: theme.neutral.foreground.scale_alpha(0.1),
                            radius: radius::SM.into(),
                        },
                        ..Style::default()
                    })
                    .into()
            } else {
                child
            }
        }))
        .spacing(4)
        .align_y(Vertical::Center)
        .into()
    }
}

crate::compose::from_slots!([W] Actions<W>, |widget| widget.into_slots());

impl<'a, Message, W> From<Button<'a, Message, W>> for Actions<Button<'a, Message, W>> {
    fn from(button: Button<'a, Message, W>) -> Self {
        actions(button)
    }
}

impl<'a> From<CopyButton<'a>> for Actions<CopyButton<'a>> {
    fn from(button: CopyButton<'a>) -> Self {
        actions(button)
    }
}
