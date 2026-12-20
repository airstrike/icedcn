//! Overlapping avatars with an optional trailing count.

use iced_core::Element;
use iced_widget::{Renderer, Space, Widget, row};
use icedcn_core::Theme;
use icedcn_core::theme::avatar::group_count_style;

use crate::compose::{Compose, Inherited, View};

use super::{Avatar, Geometry, Size, avatar};

/// Construct a group from avatars or image handles, each converted on its own.
///
/// ```ignore
/// avatar::group![avatar(&portrait).fallback("AT"), &another_portrait].count("+3")
/// ```
#[doc(hidden)]
#[macro_export]
macro_rules! __avatar_group {
    () => {
        $crate::avatar::group(std::iter::empty::<$crate::avatar::Avatar<'_>>())
    };
    ($($avatar:expr),+ $(,)?) => {
        $crate::avatar::group([
            $($crate::avatar::group::member($avatar)),*
        ])
    };
}

// Unlike a bare View, a group member keeps its size and ring controls.
#[doc(hidden)]
pub fn member<'a, Message: 'a, F, B>(
    avatar: impl Into<Avatar<'a, F, B>>,
) -> Avatar<'a, View<'a, Message>, View<'a, Message>>
where
    F: Into<View<'a, Message>>,
    B: Into<View<'a, Message>>,
{
    avatar
        .into()
        .map(Into::into, |badge| badge.map(|badge| badge.map(Into::into)))
}

/// A group of avatars, including avatars with badges.
pub struct Group<A, C = Space> {
    avatars: Vec<A>,
    count: Option<C>,
    inherited: Inherited,
}

/// Arrange avatars with 8px overlap and a 2px outer background ring.
pub fn group<'a, F, B>(
    avatars: impl IntoIterator<Item = impl Into<Avatar<'a, F, B>>>,
) -> Group<Avatar<'a, F, B>> {
    Group {
        avatars: avatars.into_iter().map(Into::into).collect(),
        count: None,
        inherited: Inherited::default(),
    }
}

impl<'a, F, B, C> Group<Avatar<'a, F, B>, C> {
    /// Append a count such as `"+3"`, or an explicitly sized stock iced icon.
    ///
    /// The chip matches any small/large member; small wins in a mixed group.
    /// Text stays 14px. Source icon sizes are 12/16/20px for small/default/large.
    pub fn count<W>(self, content: W) -> Group<Avatar<'a, F, B>, W> {
        Group {
            avatars: self.avatars,
            count: Some(content),
            inherited: self.inherited,
        }
    }

    /// Geometry of the count chip, following the source's group selectors.
    pub fn count_geometry(&self) -> Geometry {
        let mut geometry = Geometry::DEFAULT;
        for avatar in &self.avatars {
            let member = avatar.geometry();
            if member == Geometry::SM {
                return Geometry {
                    font_size: 14.0,
                    ..Geometry::SM
                };
            }
            if member == Geometry::LG {
                geometry = Geometry::LG;
            }
        }
        geometry
    }
}

impl<Message, F, B, C> Compose<Message> for Group<Avatar<'_, F, B>, C>
where
    F: Compose<Message>,
    B: Compose<Message>,
    C: Compose<Message>,
{
    fn inherit(&mut self, from: &Inherited) {
        self.inherited = self.inherited.or(*from);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        let geometry = self.count_geometry();
        let Self {
            avatars,
            count,
            inherited,
        } = *self;
        let mut children: Vec<Element<'_, Message, Theme, Renderer>> = avatars
            .into_iter()
            .map(|mut avatar| {
                avatar.inherit(&inherited);
                Box::new(avatar.ring(true)).compose()
            })
            .collect();
        if let Some(count) = count {
            let mut chip = avatar(None)
                .fallback(count)
                .size(Size(geometry))
                .ring(true)
                .style(|theme| {
                    let mut style = group_count_style(theme);
                    style.border.width = 0.0;
                    style
                });
            chip.inherit(&inherited);
            children.push(Box::new(chip).compose());
        }
        row(children).spacing(-8.0).boxed()
    }
}

impl<'a, Message: 'a, F, B, C> From<Group<Avatar<'a, F, B>, C>> for View<'a, Message>
where
    F: Into<View<'a, Message>>,
    B: Into<View<'a, Message>>,
    C: Into<View<'a, Message>>,
{
    fn from(group: Group<Avatar<'a, F, B>, C>) -> Self {
        View::new(Group {
            avatars: group.avatars.into_iter().map(member).collect(),
            count: group.count.map(Into::into),
            inherited: group.inherited,
        })
    }
}

impl<'a, Message: 'a, F, B, C> From<Group<Avatar<'a, F, B>, C>>
    for Element<'a, Message, Theme, Renderer>
where
    F: Into<View<'a, Message>>,
    B: Into<View<'a, Message>>,
    C: Into<View<'a, Message>>,
{
    fn from(group: Group<Avatar<'a, F, B>, C>) -> Self {
        View::from(group).compose()
    }
}
