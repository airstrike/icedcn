//! The row below the content, such as for a Show More button.

use iced_core::Element;
use iced_core::Length::Fill;
use iced_core::alignment::{Horizontal, Vertical};
use iced_widget::Renderer;
use icedcn_core::Theme;

use crate::compose::{Compose, Inherited, View};
use crate::{Row, container};

/// A row below the content, 8px apart and muted.
pub struct Footer<W> {
    children: Vec<W>,
    align_x: Horizontal,
}

/// A footer holding one child.
pub fn footer<W>(child: W) -> Footer<W> {
    Footer {
        children: vec![child],
        align_x: Horizontal::Left,
    }
}

impl<W> Footer<W> {
    /// Add a child after the others.
    pub fn push(mut self, child: W) -> Self {
        self.children.push(child);
        self
    }

    /// Place the children along the row, like `justify-center`.
    pub fn align_x(mut self, align: impl Into<Horizontal>) -> Self {
        self.align_x = align.into();
        self
    }

    pub(super) fn into_slots<'a, Message>(self) -> Footer<View<'a, Message>>
    where
        W: Into<View<'a, Message>>,
    {
        Footer {
            children: self.children.into_iter().map(Into::into).collect(),
            align_x: self.align_x,
        }
    }
}
impl<'a, Message: 'a> Compose<Message> for Footer<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        for child in &mut self.children {
            child.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Self { children, align_x } = *self;
        let row = Row::with_children(children)
            .spacing(8)
            .align_y(Vertical::Center);
        container(row).width(Fill).align_x(align_x).into()
    }
}

crate::compose::from_slots!([W] Footer<W>, |widget| widget.into_slots());
