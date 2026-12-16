//! SidebarMenuAction — ghost-style action button for sidebar menu items
//!
//! A small ghost button intended for inline actions on menu items
//! (e.g. a "..." or "+" button next to a menu item label).
//!
//! # Example
//!
//! ```ignore
//! use icedcn::widget::sidebar;
//!
//! sidebar::menu_action(icon::plus())
//!     .on_press(Message::AddItem)
//! ```

use iced_widget::Renderer;

use crate::Size;
use crate::button::widget;
use crate::compose::{Compose, Inherited, View};
use icedcn_core::Theme;
use icedcn_core::theme::button;

/// A ghost-style action button for sidebar menu items.
///
/// Small (20x20), ghost styling, centered content.
pub struct SidebarMenuAction<Message, W> {
    content: W,
    on_press: Option<Message>,
}

/// Create a sidebar menu action button (ghost-style, 20x20).
pub fn menu_action<Message, W>(content: W) -> SidebarMenuAction<Message, W> {
    SidebarMenuAction {
        content,
        on_press: None,
    }
}

impl<Message, W> SidebarMenuAction<Message, W> {
    /// Set the message to emit on press.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }
}

crate::compose::from_slots!([W; Clone] SidebarMenuAction<Message, W>, |widget| SidebarMenuAction {
    content: widget.content.into(),
    on_press: widget.on_press,
});
impl<'a, Message: Clone + 'a> Compose<Message> for SidebarMenuAction<Message, View<'a, Message>> {
    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let action = *self;

        let mut child = action.content;
        child.inherit(&Inherited::default().with_size(Size::Xs));
        let content_iced = child.compose();

        // 20x20, our raw button with translate(false) and ghost style
        let style: widget::StyleFn<'a, Theme> = Box::new(|t, s: widget::Status| {
            let status: iced_widget::button::Status = s.into();
            let iced: iced_widget::button::Style = button::ghost(t, status).into();
            iced.into()
        });
        let mut raw_btn = widget::Button::new(iced_widget::center(content_iced))
            .width(20.0)
            .height(20.0)
            .padding(0)
            .translate(false)
            .style(style);

        if let Some(on_press) = action.on_press {
            raw_btn = raw_btn.on_press(on_press);
        }

        raw_btn.into()
    }
}
