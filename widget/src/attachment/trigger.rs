use crate::button::widget::{Button, Style, StyleFn};
use crate::{Compose, Inherited, View};
use iced_core::Length::Fill;
use iced_core::{Element, mouse};
use iced_widget::{Renderer, Widget};
use icedcn_core::Theme;

/// A transparent, keyboard-accessible target for an entire attachment.
pub struct Trigger<Message, W> {
    content: W,
    press: Option<Message>,
    disabled: bool,
}

pub fn trigger<Message, W>(content: W) -> Trigger<Message, W> {
    Trigger {
        content,
        press: None,
        disabled: false,
    }
}
impl<Message, W> Trigger<Message, W> {
    pub fn on_press(mut self, message: Message) -> Self {
        self.press = Some(message);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl<'a, Message: Clone + 'a> Compose<Message> for Trigger<Message, View<'a, Message>> {
    fn inherit(&mut self, inherited: &Inherited) {
        self.disabled |= inherited.is_disabled();
        self.content.inherit(&(*inherited).with_selectable(false));
    }
    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        Button::new(self.content.compose())
            .width(Fill)
            .height(Fill)
            .padding(0)
            .translate(false)
            .interaction(mouse::Interaction::Pointer)
            .disabled(self.disabled)
            .on_press_maybe(self.press)
            .style(Box::new(|_: &Theme, _| Style::default()) as StyleFn<Theme>)
            .boxed()
    }
}
crate::compose::from_slots!([W; Clone] Trigger<Message, W>, |widget| Trigger {
    content: widget.content.into(),
    press: widget.press,
    disabled: widget.disabled,
});
