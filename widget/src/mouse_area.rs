//! Messages for the mouse events over some content.
//!
//! ```ignore
//! use icedcn::widget::{mouse_area, row};
//!
//! mouse_area(row!["Inbox", count]).on_right_press(Message::Menu)
//! ```

use crate::compose::{Compose, Inherited};
use iced_core::mouse::{Interaction, ScrollDelta};
use iced_core::{Element, Point};
use iced_widget::{Renderer, Widget};
use icedcn_core::Theme;

/// Emits messages for the mouse events over its content. The content
/// receives the settings its parent cascades.
pub struct MouseArea<'a, Message, W> {
    content: W,
    on_press: Option<Message>,
    on_release: Option<Message>,
    on_double_click: Option<Message>,
    on_right_press: Option<Message>,
    on_right_release: Option<Message>,
    on_middle_press: Option<Message>,
    on_middle_release: Option<Message>,
    on_enter: Option<Message>,
    on_exit: Option<Message>,
    on_move: Option<Box<dyn Fn(Point) -> Message + 'a>>,
    on_scroll: Option<Box<dyn Fn(ScrollDelta) -> Message + 'a>>,
    interaction: Option<Interaction>,
}

impl<'a, Message, W> MouseArea<'a, Message, W> {
    /// Watch the mouse over `content`.
    pub fn new(content: W) -> Self {
        Self {
            content,
            on_press: None,
            on_release: None,
            on_double_click: None,
            on_right_press: None,
            on_right_release: None,
            on_middle_press: None,
            on_middle_release: None,
            on_enter: None,
            on_exit: None,
            on_move: None,
            on_scroll: None,
            interaction: None,
        }
    }

    /// Set the message for a left button press.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Set the message for a left button release.
    pub fn on_release(mut self, message: Message) -> Self {
        self.on_release = Some(message);
        self
    }

    /// Set the message for a double click, besides the messages of its presses and releases.
    pub fn on_double_click(mut self, message: Message) -> Self {
        self.on_double_click = Some(message);
        self
    }

    /// Set the message for a right button press.
    pub fn on_right_press(mut self, message: Message) -> Self {
        self.on_right_press = Some(message);
        self
    }

    /// Set the message for a right button release.
    pub fn on_right_release(mut self, message: Message) -> Self {
        self.on_right_release = Some(message);
        self
    }

    /// Set the message for a middle button press.
    pub fn on_middle_press(mut self, message: Message) -> Self {
        self.on_middle_press = Some(message);
        self
    }

    /// Set the message for a middle button release.
    pub fn on_middle_release(mut self, message: Message) -> Self {
        self.on_middle_release = Some(message);
        self
    }

    /// Set the message for the pointer entering the area.
    pub fn on_enter(mut self, message: Message) -> Self {
        self.on_enter = Some(message);
        self
    }

    /// Set the message for the pointer leaving the area.
    pub fn on_exit(mut self, message: Message) -> Self {
        self.on_exit = Some(message);
        self
    }

    /// Set the message for the pointer moving to a position in the area.
    pub fn on_move(mut self, on_move: impl Fn(Point) -> Message + 'a) -> Self {
        self.on_move = Some(Box::new(on_move));
        self
    }

    /// Set the message for the scroll wheel.
    pub fn on_scroll(mut self, on_scroll: impl Fn(ScrollDelta) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(on_scroll));
        self
    }

    /// Set the pointer shown over the area where its content sets none.
    pub fn interaction(mut self, interaction: Interaction) -> Self {
        self.interaction = Some(interaction);
        self
    }
}

crate::compose::from_slots!([W; Clone] MouseArea<'a, Message, W>, |widget| MouseArea {
    content: widget.content.into(),
    on_press: widget.on_press,
    on_release: widget.on_release,
    on_double_click: widget.on_double_click,
    on_right_press: widget.on_right_press,
    on_right_release: widget.on_right_release,
    on_middle_press: widget.on_middle_press,
    on_middle_release: widget.on_middle_release,
    on_enter: widget.on_enter,
    on_exit: widget.on_exit,
    on_move: widget.on_move,
    on_scroll: widget.on_scroll,
    interaction: widget.interaction,
});

impl<Message: Clone, W: Compose<Message>> Compose<Message> for MouseArea<'_, Message, W> {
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
        let mut area = iced_widget::MouseArea::new(Box::new(self.content).compose());

        if let Some(message) = self.on_press {
            area = area.on_press(message);
        }
        if let Some(message) = self.on_release {
            area = area.on_release(message);
        }
        if let Some(message) = self.on_double_click {
            area = area.on_double_click(message);
        }
        if let Some(message) = self.on_right_press {
            area = area.on_right_press(message);
        }
        if let Some(message) = self.on_right_release {
            area = area.on_right_release(message);
        }
        if let Some(message) = self.on_middle_press {
            area = area.on_middle_press(message);
        }
        if let Some(message) = self.on_middle_release {
            area = area.on_middle_release(message);
        }
        if let Some(message) = self.on_enter {
            area = area.on_enter(message);
        }
        if let Some(message) = self.on_exit {
            area = area.on_exit(message);
        }
        if let Some(on_move) = self.on_move {
            area = area.on_move(on_move);
        }
        if let Some(on_scroll) = self.on_scroll {
            area = area.on_scroll(on_scroll);
        }
        if let Some(interaction) = self.interaction {
            area = area.interaction(interaction);
        }

        area.boxed()
    }
}
