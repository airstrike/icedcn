//! Related controls joined through the ordinary Compose/View contract.
use crate::compose::{Compose, Inherited};
use iced_core::Length;
use iced_widget::{Renderer, Widget};
use icedcn_core::Theme;

pub(crate) mod join;
pub mod separator;
pub mod text;
mod widget;
pub use icedcn_core::{Horizontal, Orientation, Vertical};
pub use join::Join;
pub use separator::Separator;
pub use text::Text;

/// A row or column of joined controls, or spaced nested groups.
pub struct ButtonGroup<W> {
    children: Vec<W>,
    orientation: Orientation,
    width: Length,
    inherited: Inherited,
}

/// Group related controls. Use [`button::group!`](crate::button::group!) for mixed child types.
pub fn group<W>(children: impl IntoIterator<Item = W>) -> ButtonGroup<W> {
    ButtonGroup {
        children: children.into_iter().collect(),
        orientation: Horizontal,
        width: Length::Shrink,
        inherited: Inherited::default(),
    }
}
/// A divider inside a button group; vertical by default.
pub fn separator() -> Separator {
    Separator::new()
}
/// Muted text or a custom label inside a button group.
pub fn text<W>(content: W) -> Text<W> {
    Text::new(content)
}

impl<W> ButtonGroup<W> {
    /// Set the group axis; horizontal by default.
    pub fn orientation(mut self, orientation: impl Into<Orientation>) -> Self {
        self.orientation = orientation.into();
        self
    }
    /// Set the group's width; shrink to its controls by default.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}
impl<Message, W: Compose<Message>> Compose<Message> for ButtonGroup<W> {
    fn is_button_group(&self) -> bool {
        true
    }
    fn inherit(&mut self, from: &Inherited) {
        self.inherited = self.inherited.or(from.without_join());
    }
    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        let total = self.children.len();
        let spacing = if self.children.iter().any(Compose::is_button_group) {
            8.
        } else {
            0.
        };
        let inherited = self.inherited.without_join();
        let orientation = self.orientation;
        let children = self
            .children
            .into_iter()
            .enumerate()
            .map(|(index, mut child)| {
                child.inherit(&inherited.with_join(Join {
                    orientation,
                    first: index == 0,
                    last: index + 1 == total,
                }));
                Box::new(child).compose()
            })
            .collect();
        widget::Group::new(children, orientation, self.width, spacing).boxed()
    }
}
crate::compose::from_list!(ButtonGroup {
    children,
    orientation,
    width,
    inherited
});

/// Compose related controls with the same children accepted by rows and columns.
#[doc(hidden)]
#[macro_export]
macro_rules! __button_group {
    () => { $crate::button::group(::core::iter::empty::<$crate::View<'_, _>>()) };
    ($($child:expr),+ $(,)?) => { $crate::button::group([
        $(Into::<$crate::compose::View<'_, _>>::into($child)),+
    ]) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{View, button, input, input_group, reveal};

    #[test]
    fn labels_can_be_borrowed_by_different_controls() {
        let label = String::from("User");
        let prefix = || text(label.as_str());
        let _: View<'_, u8> = group([prefix()]).into();
        let _: View<'_, String> = button::group![prefix(), button("Save")].into();
        let _: View<'_, u8> = button::group![].into();
        let _: View<'_, u8> = input_group(input("Name"))
            .addon(input_group::addon(prefix()))
            .addon(input_group::addon("Required"))
            .into();
        let preview = || reveal(prefix(), label.as_str());
        let _: View<'_, u8> = preview().into();
        let _: View<'_, String> = preview().into();
    }
}
