use crate::flex::Settings;
use iced_core::Alignment;
use iced_core::alignment::Horizontal;

/// Create a [`Row`] with the given children.
///
/// ```ignore
/// row!["hello", icon::arrow_up(), text::p("world")]
/// ```
#[macro_export]
macro_rules! row {
    () => {
        $crate::row::Row::<$crate::View<'_, _>>::new()
    };
    ($($child:expr),+ $(,)?) => {
        $crate::row::Row::with_children([
            $(Into::<$crate::compose::View<'_, _>>::into($child)),+
        ])
    };
}

/// Distributes its children horizontally. The [`row!`](crate::row!) macro
/// accepts mixed children, while [`row`](crate::row()) keeps their type.
pub struct Row<W> {
    pub(crate) children: Vec<W>,
    pub(crate) settings: Settings,
}

impl<W> Row<W> {
    /// Wrap children to another line when they exceed the available width.
    pub fn wrap(mut self) -> Self {
        self.settings.wrap = true;
        self
    }

    /// Align each line horizontally when the row wraps.
    pub fn align_x(mut self, align: impl Into<Horizontal>) -> Self {
        self.settings.align_x = align.into();
        self
    }

    /// Sets the vertical alignment of the children.
    pub fn align_y(mut self, align: impl Into<Alignment>) -> Self {
        self.settings.align = align.into();
        self
    }
}
