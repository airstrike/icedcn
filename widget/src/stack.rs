//! Layers on top of each other.

use crate::compose::{Compose, Inherited};
use iced_core::{Element, Length};
use iced_widget::{Renderer, Widget};
use icedcn_core::Theme;

/// Create a [`Stack`] with the given layers, the first at the bottom.
///
/// ```ignore
/// stack![image, container("Caption").padding(8)]
/// ```
#[macro_export]
macro_rules! stack {
    () => {
        $crate::stack::Stack::<$crate::View<'_, _>>::new()
    };
    ($($child:expr),+ $(,)?) => {
        $crate::stack::Stack::with_children([
            $(Into::<$crate::compose::View<'_, _>>::into($child)),+
        ])
    };
}

/// Displays its children on top of each other. The first one sets the size,
/// and [`push_under`](Self::push_under) adds a layer below it. Every layer
/// receives the settings the parent cascades. The
/// [`stack!`](crate::stack!) macro accepts mixed children, while
/// [`stack`](crate::stack()) keeps their type.
///
/// Void children are left out, except those pushed under.
pub struct Stack<W> {
    children: Vec<W>,
    under: usize,
    width: Length,
    height: Length,
    clip: bool,
}

impl<W> Stack<W> {
    /// Creates an empty [`Stack`].
    pub fn new() -> Self {
        Self::from_vec(Vec::new())
    }

    /// Creates an empty [`Stack`] with room for `capacity` layers.
    pub fn with_capacity(capacity: usize) -> Self {
        Self::from_vec(Vec::with_capacity(capacity))
    }

    /// Creates a [`Stack`] from the given layers.
    pub fn with_children(children: impl IntoIterator<Item = W>) -> Self {
        Self::from_vec(children.into_iter().collect())
    }

    /// Reuses an existing vector of layers.
    pub fn from_vec(children: Vec<W>) -> Self {
        Self {
            children,
            under: 0,
            width: Length::Fit,
            height: Length::Fit,
            clip: false,
        }
    }

    /// Sets the width of the [`Stack`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height of the [`Stack`].
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Adds a layer on top.
    pub fn push(mut self, child: W) -> Self {
        self.children.push(child);
        self
    }

    /// Adds a layer below all others. It does not change the size.
    pub fn push_under(mut self, child: W) -> Self {
        self.children.insert(0, child);
        self.under += 1;
        self
    }

    /// Adds each of the given layers on top.
    pub fn extend(mut self, children: impl IntoIterator<Item = W>) -> Self {
        self.children.extend(children);
        self
    }

    /// Sets whether to clip layers that overflow (off by default).
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }
}

impl<W> Default for Stack<W> {
    fn default() -> Self {
        Self::new()
    }
}

crate::compose::from_list!(Stack {
    children,
    under,
    width,
    height,
    clip,
});

impl<Message, W: Compose<Message>> Compose<Message> for Stack<W> {
    fn has_card_footer(&self) -> bool {
        self.children.iter().any(Compose::has_card_footer)
    }

    fn inherit(&mut self, from: &Inherited) {
        for child in &mut self.children {
            child.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        let mut under: Vec<_> = self
            .children
            .into_iter()
            .map(|child| Box::new(child).compose())
            .collect();
        let above = under.split_off(self.under);
        let stack = iced_widget::Stack::with_children(above)
            .width(self.width)
            .height(self.height)
            .clip(self.clip);

        under
            .into_iter()
            .rev()
            .fold(stack, iced_widget::Stack::push_under)
            .boxed()
    }
}
