//! A muted text surface that participates in button-group joining.
use crate::compose::{Compose, Inherited};
use crate::input_group::widget::Surface;
use crate::{Size, Weight, container};
use iced_core::{Element, Padding};
use iced_widget::{Renderer, Widget};
use icedcn_core::theme::text_input;
use icedcn_core::{Theme, radius};

/// A bordered, muted label. Content accepts the same slots as a button.
pub struct Text<W> {
    content: W,
    inherited: Inherited,
}
impl<W> Text<W> {
    pub(super) fn new(content: W) -> Self {
        Self {
            content,
            inherited: Inherited::default(),
        }
    }
}
crate::compose::from_child!(Text { inherited });

impl<Message, W: Compose<Message>> Compose<Message> for Text<W> {
    fn inherit(&mut self, from: &Inherited) {
        self.inherited = self.inherited.or(*from);
    }
    fn compose<'b>(mut self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        let inherited = self.inherited.without_join();
        self.content.inherit(
            &inherited.or(Inherited::default()
                .with_size(Size::Default)
                .with_weight(Weight::Medium)),
        );
        let padding = Padding::from([1., 11.]);
        let padding = self
            .inherited
            .join()
            .map_or(padding, |join| join.padding(padding, 1.));
        let content = Box::new(
            container(self.content)
                .padding(padding)
                .center_y(inherited.size().unwrap_or_default().height()),
        )
        .compose();
        Surface::new(
            content,
            Box::new(|theme, status| {
                let mut style = text_input::default(theme, status);
                style.background = theme.muted.base.into();
                style.border.color = theme.neutral.border;
                style.border.radius = theme.control_radius(radius::LG).into();
                style.ring = None;
                style
            }),
        )
        .join(self.inherited.join())
        .disabled(inherited.is_disabled())
        .boxed()
    }
}
