//! The row above the content: a title and actions.
use std::borrow::Cow;

use iced_core::Element;
use iced_core::Length::Fill;
use iced_core::alignment::Vertical;
use iced_core::text::Wrapping;
use iced_widget::{Renderer, Space, Widget};
use icedcn_core::Theme;
use icedcn_core::theme::container::Style;

use super::{Actions, Placement, Spec, frame};
use crate::compose::{Compose, Inherited, View};
use crate::text::Ellipsis;
use crate::{Weight, container, row};

/// The lead of a [`Header`]: a [`Title`], a string (which becomes one), or any
/// other child, such as a link around a title.
pub enum HeaderItem<'a, Message> {
    Title(Title<'a, TitleItem<'a, Message>>),
    Other(View<'a, Message>),
}

impl<'a, Message, L: Into<TitleItem<'a, Message>>> From<Title<'a, L>> for HeaderItem<'a, Message> {
    fn from(title: Title<'a, L>) -> Self {
        HeaderItem::Title(Title {
            icon: title.icon,
            label: title.label.into(),
            inherited: title.inherited,
        })
    }
}
impl<'a, Message> From<View<'a, Message>> for HeaderItem<'a, Message> {
    fn from(slot: View<'a, Message>) -> Self {
        HeaderItem::Other(slot)
    }
}
impl<'a, Message: Clone + 'a, W: Into<View<'a, Message>> + 'a> From<crate::Button<'a, Message, W>>
    for HeaderItem<'a, Message>
{
    fn from(button: crate::Button<'a, Message, W>) -> Self {
        HeaderItem::Other(button.into())
    }
}
impl<'a, Message: 'a> From<&'a str> for HeaderItem<'a, Message> {
    fn from(value: &'a str) -> Self {
        title(value).into()
    }
}
impl<'a, Message: 'a> From<String> for HeaderItem<'a, Message> {
    fn from(value: String) -> Self {
        title(value).into()
    }
}
impl<'a, Message: 'a> From<Cow<'a, str>> for HeaderItem<'a, Message> {
    fn from(value: Cow<'a, str>) -> Self {
        title(value).into()
    }
}

/// A row above the content for a title and actions.
pub struct Header<T, A = Space> {
    title: T,
    actions: Option<Actions<A>>,
}

/// A header led by a filename, a styled title or another widget.
pub fn header<T>(title: T) -> Header<T> {
    Header {
        title,
        actions: None,
    }
}

impl<T, A> Header<T, A> {
    /// Actions at the end of the header, either a group or one button.
    pub fn actions<W>(self, actions: impl Into<Actions<W>>) -> Header<T, W> {
        Header {
            title: self.title,
            actions: Some(actions.into()),
        }
    }

    pub(super) fn view<'a, Message: 'a>(
        self,
        compact: bool,
        spec: Spec,
        inherited: &Inherited,
    ) -> Element<'a, Message, Theme, Renderer>
    where
        T: Into<HeaderItem<'a, Message>>,
        A: Into<View<'a, Message>>,
    {
        let text = Inherited::default()
            .with_size(if compact {
                crate::Size::Xs
            } else {
                crate::Size::Default
            })
            .with_weight(Weight::Medium);
        let mut header = row![].width(Fill).spacing(8).align_y(Vertical::Center);
        match self.title.into() {
            HeaderItem::Title(mut title) => {
                title.inherited = text.or(title.inherited).or(*inherited);
                header = header.push(
                    container(title)
                        .width(Fill)
                        .clip(true)
                        .style(move |theme: &Theme| Style {
                            text_color: spec.resolve(theme).text_color,
                            ..Style::default()
                        })
                        .into(),
                );
            }
            HeaderItem::Other(mut slot) => {
                slot.inherit(inherited);
                slot.inherit(&text);
                header = header.push(slot);
            }
        }
        if let Some(actions) = self.actions {
            let mut actions = actions.into_slots();
            actions.inherit(inherited);
            actions.inherit(&Inherited::default().with_code_actions(Placement::Header));
            header = header.push(
                frame::Frame::actions(View::from(actions).compose())
                    .boxed()
                    .into(),
            );
        }
        header.into()
    }
}

/// A child of a [`Title`]. A string is a label that truncates.
pub enum TitleItem<'a, Message> {
    Label(Cow<'a, str>),
    View(View<'a, Message>),
}

impl<'a, Message> From<&'a str> for TitleItem<'a, Message> {
    fn from(value: &'a str) -> Self {
        TitleItem::Label(value.into())
    }
}
impl<'a, Message> From<String> for TitleItem<'a, Message> {
    fn from(value: String) -> Self {
        TitleItem::Label(value.into())
    }
}
impl<'a, Message> From<Cow<'a, str>> for TitleItem<'a, Message> {
    fn from(value: Cow<'a, str>) -> Self {
        TitleItem::Label(value)
    }
}
impl<'a, Message> From<View<'a, Message>> for TitleItem<'a, Message> {
    fn from(slot: View<'a, Message>) -> Self {
        TitleItem::View(slot)
    }
}
impl<'a, Message: 'a> From<iced_widget::Text<'a, Theme>> for TitleItem<'a, Message> {
    fn from(icon: iced_widget::Text<'a, Theme>) -> Self {
        TitleItem::View(icon.into())
    }
}
impl<'a, Message: 'a> From<crate::Text<'a>> for TitleItem<'a, Message> {
    fn from(text: crate::Text<'a>) -> Self {
        TitleItem::View(text.into())
    }
}
impl<'a, Message: 'a> From<Element<'a, Message, Theme, Renderer>> for TitleItem<'a, Message> {
    fn from(element: Element<'a, Message, Theme, Renderer>) -> Self {
        TitleItem::View(element.into())
    }
}

/// A filename or a label, with an optional icon. It truncates.
pub struct Title<'a, L> {
    icon: Option<iced_widget::Text<'a, Theme>>,
    label: L,
    inherited: Inherited,
}

/// A title showing `label`.
pub fn title<'a, L>(label: L) -> Title<'a, L> {
    Title {
        icon: None,
        label,
        inherited: Inherited::default(),
    }
}

impl<'a, L> Title<'a, L> {
    /// An icon before the label, sized 14px (`[&_svg]:size-3.5`) and 6px apart.
    pub fn icon(mut self, icon: impl Into<iced_widget::Text<'a, Theme>>) -> Self {
        self.icon = Some(icon.into().size(14));
        self
    }
}

impl<'a, Message: 'a, L: Into<TitleItem<'a, Message>>> Compose<Message> for Title<'a, L> {
    fn inherit(&mut self, from: &Inherited) {
        self.inherited = self.inherited.or(*from);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Self {
            icon,
            label,
            inherited,
        } = *self;
        let mut label = match label.into() {
            TitleItem::Label(value) => crate::text(value)
                .width(Fill)
                .wrapping(Wrapping::None)
                .ellipsis(Ellipsis::End)
                .into(),
            TitleItem::View(slot) => slot,
        };
        label.inherit(&inherited);
        let Some(icon) = icon else {
            return label.compose();
        };
        row![icon, label]
            .width(Fill)
            .spacing(6)
            .align_y(Vertical::Center)
            .into()
    }
}

crate::compose::from_compose!([L] Title<'a, L>);
