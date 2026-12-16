//! A conversation turn with an avatar, content and lightweight metadata.
use crate::text;
use crate::{Column, Compose, Inherited, Size, View, Weight, column, container, row};
use iced_core::Element;
use iced_core::Length::Fill;
use iced_core::Padding;
use iced_core::alignment::{Horizontal, Vertical};
use iced_widget::{Renderer, Space};
use icedcn_core::Theme;
use icedcn_core::theme::{Fg, container::Transparent};

pub struct Message<W, A = Space, H = Space, F = Space> {
    content: W,
    avatar: Option<A>,
    header: Option<H>,
    footer: Option<F>,
    align: Horizontal,
    metadata_padding: Padding,
}
pub fn message<W>(content: W) -> Message<W> {
    Message {
        content,
        avatar: None,
        header: None,
        footer: None,
        align: Horizontal::Left,
        metadata_padding: [0, 12].into(),
    }
}
pub fn group<W>(items: impl IntoIterator<Item = W>) -> Column<W> {
    column(items).spacing(8).width(Fill)
}
impl<W, A, H, F> Message<W, A, H, F> {
    pub fn align(mut self, align: Horizontal) -> Self {
        self.align = align;
        self
    }
    pub fn avatar<U>(self, avatar: U) -> Message<W, U, H, F> {
        Message {
            content: self.content,
            avatar: Some(avatar),
            header: self.header,
            footer: self.footer,
            align: self.align,
            metadata_padding: self.metadata_padding,
        }
    }
    pub fn header<U>(self, header: U) -> Message<W, A, U, F> {
        Message {
            content: self.content,
            avatar: self.avatar,
            header: Some(header),
            footer: self.footer,
            align: self.align,
            metadata_padding: self.metadata_padding,
        }
    }
    /// Align the header and footer to the content's inset. A ghost bubble
    /// has no horizontal padding, so its metadata uses zero as well.
    pub fn metadata_padding(mut self, padding: impl Into<Padding>) -> Self {
        self.metadata_padding = padding.into();
        self
    }
    pub fn footer<U>(self, footer: U) -> Message<W, A, H, U> {
        Message {
            content: self.content,
            avatar: self.avatar,
            header: self.header,
            footer: Some(footer),
            align: self.align,
            metadata_padding: self.metadata_padding,
        }
    }
}
fn metadata<'a, Event: 'a>(
    mut content: View<'a, Event>,
    align: Horizontal,
    padding: Padding,
) -> View<'a, Event> {
    content.inherit(
        &Inherited::default()
            .with_size(Size::Xs)
            .with_weight(Weight::Medium),
    );
    container(content)
        .padding(padding)
        .width(Fill)
        .align_x(align)
        .style(Transparent + Fg::MutedForeground)
        .into()
}
crate::compose::from_slots!([W, A, H, F] crate::message::Message<W, A, H, F>, |widget| crate::message::Message {
        content: widget.content.into(),
        avatar: widget.avatar.map(Into::into),
        header: widget.header.map(Into::into),
        footer: widget.footer.map(Into::into),
        align: widget.align,
        metadata_padding: widget.metadata_padding,
});

impl<'a, Event: 'a> Compose<Event>
    for Message<View<'a, Event>, View<'a, Event>, View<'a, Event>, View<'a, Event>>
{
    fn inherit(&mut self, from: &Inherited) {
        self.content.inherit(from);
        for slot in [&mut self.avatar, &mut self.header, &mut self.footer]
            .into_iter()
            .flatten()
        {
            slot.inherit(from);
        }
    }
    fn compose<'b>(mut self: Box<Self>) -> Element<'b, Event, Theme, Renderer>
    where
        Self: 'b,
    {
        self.content.inherit(
            &Inherited::default()
                .with_size(text::size::SM)
                .with_conversation_alignment(self.align),
        );
        let footer_present = self.footer.is_some();
        let mut body = column(Vec::new())
            .width(Fill)
            .align_x(self.align)
            .spacing(10);
        if let Some(header) = self.header {
            body = body.push(metadata(header, self.align, self.metadata_padding));
        }
        body = body.push(self.content);
        if let Some(footer) = self.footer {
            body = body.push(metadata(footer, self.align, self.metadata_padding));
        }
        let Some(avatar) = self.avatar else {
            return body.into();
        };
        let avatar =
            container(avatar)
                .center_x(32)
                .padding([0, 0, if footer_present { 32 } else { 0 }, 0]);
        let line = if self.align == Horizontal::Right {
            row![body, avatar]
        } else {
            row![avatar, body]
        };
        line.width(Fill).align_y(Vertical::Bottom).spacing(8).into()
    }
}

/// Combine children of different types in one group.
#[doc(hidden)]
#[macro_export]
macro_rules! __message_group {
    () => { $crate::message::group::<$crate::View<'_, _>>([]) };
    ($($child:expr),+ $(,)?) => {
        $crate::message::group([$($crate::View::from($child)),+])
    };
}
pub use crate::__message_group as group;
