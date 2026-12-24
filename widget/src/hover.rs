//! Content shown over other content while the pointer is over it.
//!
//! ```ignore
//! use icedcn::widget::{button, hover};
//!
//! hover(message, button("Reply"))
//! ```

use crate::compose::{Compose, Inherited};
use iced_core::Element;
use iced_widget::{Renderer, Widget};
use icedcn_core::Theme;

/// A base with a layer on top that shows while the pointer is over the base,
/// or while the layer has the focus or an open overlay. Both receive the
/// settings their parent cascades.
pub struct Hover<W, V> {
    base: W,
    top: V,
}

impl<W, V> Hover<W, V> {
    /// Show `top` over `base` while the pointer is over `base`.
    pub fn new(base: W, top: V) -> Self {
        Self { base, top }
    }
}

crate::compose::from_slots!([W, V] Hover<W, V>, |widget| Hover {
    base: widget.base.into(),
    top: widget.top.into(),
});

impl<Message, W: Compose<Message>, V: Compose<Message>> Compose<Message> for Hover<W, V> {
    fn has_card_footer(&self) -> bool {
        self.base.has_card_footer() || self.top.has_card_footer()
    }

    fn inherit(&mut self, from: &Inherited) {
        self.base.inherit(from);
        self.top.inherit(from);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        iced_widget::Hover::new(Box::new(self.base).compose(), Box::new(self.top).compose()).boxed()
    }
}
