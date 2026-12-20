//! Keyboard shortcut labels. [`group`] and `kbd::group!` arrange several keycaps with a
//! four-pixel gap.
//!
//! # Example
//!
//! ```ignore
//! use icedcn::widget::kbd;
//!
//! kbd::group![kbd("⌘"), kbd("⇧"), kbd("⌥"), kbd("⌃")]
//! kbd::group![kbd("Ctrl"), "+", kbd("B")]
//!
//! // Inside tooltip content.
//! kbd("S").style(kbd::Tooltip)
//! ```

use iced_core::Alignment;
use iced_core::Length::Shrink;
use iced_core::alignment::{Horizontal, Vertical};
use iced_widget::Renderer;
use icedcn_core::Theme;
use icedcn_core::theme::container::Spec;

use crate::compose::{Compose, Inherited};
use crate::row::Row;
use crate::{Size, Weight};

pub use crate::__kbd_group as group;
pub use icedcn_core::theme::kbd::{Default, Tooltip};

/// Lay out keys in a kbd group.
///
/// ```ignore
/// kbd::group![kbd("Ctrl"), "+", kbd("B")]
/// ```
#[doc(hidden)]
#[macro_export]
macro_rules! __kbd_group {
    () => { $crate::kbd::group::<$crate::View<'_, _>>([]) };
    ($($child:expr),+ $(,)?) => {
        $crate::kbd::group([
            $(Into::<$crate::compose::View<'_, _>>::into($child)),+
        ])
    };
}

/// A keyboard key.
///
/// ```
/// use icedcn_widget::{Kbd, kbd};
///
/// fn shortcut(label: &str) -> Kbd<&str> {
///     kbd(label).style(kbd::Tooltip)
/// }
/// ```
pub struct Kbd<W> {
    content: W,
    style: Spec,
}

/// Create a [`Kbd`] showing `content`.
pub fn kbd<W>(content: W) -> Kbd<W> {
    Kbd {
        content,
        style: Default.into(),
    }
}

impl<W> Kbd<W> {
    /// Set the style: `kbd::Tooltip` inside tooltip content, or a tweaked
    /// `Spec`.
    pub fn style(mut self, style: impl Into<Spec>) -> Self {
        self.style = style.into();
        self
    }
}

crate::compose::from_child!(Kbd { style });

impl<Message, W: Compose<Message>> Compose<Message> for Kbd<W> {
    fn inherit(&mut self, from: &Inherited) {
        // `text-xs font-medium`, icons at `size-3`.
        self.content.inherit(
            &from
                .with_size(Size::Xs)
                .with_text_size(Size::Xs)
                .with_weight(Weight::Medium),
        );
    }

    fn compose<'b>(mut self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        self.inherit(&Inherited::default());

        // `h-5 min-w-5 px-1`, centered.
        let key = crate::container(self.content)
            .width(Shrink.min(20))
            .height(20)
            .padding([0, 4])
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .style(self.style);
        Box::new(key).compose()
    }
}

/// Lay `keys` out in a row with a 4px gap (`KbdGroup`).
pub fn group<W>(keys: impl IntoIterator<Item = W>) -> Row<W> {
    Row::with_children(keys)
        .spacing(4)
        .align_y(Alignment::Center)
}
