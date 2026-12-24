//! Content that keeps mouse presses from the layers below it.
//!
//! ```ignore
//! use icedcn::widget::{container, opaque, stack};
//!
//! stack![page, opaque(container(panel).padding(16))]
//! ```
//!
//! [`theme::opaque`](icedcn_core::theme::opaque) is a style tweak that
//! replaces a translucent background and has no effect on the mouse.

use crate::compose::{Compose, Inherited};
use iced_core::Element;
use iced_widget::{Renderer, Widget};
use icedcn_core::Theme;

/// Content that captures the mouse presses over it. The content receives
/// the settings its parent cascades.
pub struct Opaque<W> {
    content: W,
    capture_scroll: bool,
}

impl<W> Opaque<W> {
    /// Capture the mouse presses over `content`.
    pub fn new(content: W) -> Self {
        Self {
            content,
            capture_scroll: false,
        }
    }

    /// Set whether to capture the scroll wheel too (off by default).
    pub fn capture_scroll(mut self, capture: bool) -> Self {
        self.capture_scroll = capture;
        self
    }
}

crate::compose::from_child!(Opaque { capture_scroll });

impl<Message, W: Compose<Message>> Compose<Message> for Opaque<W> {
    fn has_card_footer(&self) -> bool {
        self.content.has_card_footer()
    }

    fn inherit(&mut self, from: &Inherited) {
        self.content.inherit(from);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        iced_widget::Opaque::new(Box::new(self.content).compose())
            .capture_scroll(self.capture_scroll)
            .boxed()
    }
}
