use crate::flex::Settings;
use iced_core::alignment::Horizontal;

/// Create a [`Column`] with the given children.
///
/// ```ignore
/// column!["hello", text::p("world")]
/// ```
#[macro_export]
macro_rules! column {
    () => {
        $crate::column::Column::<$crate::View<'_, _>>::new()
    };
    ($($child:expr),+ $(,)?) => {
        $crate::column::Column::with_children([
            $(Into::<$crate::compose::View<'_, _>>::into($child)),+
        ])
    };
}

/// Distributes its children vertically. The [`column!`](crate::column!) macro
/// accepts mixed children, while [`column`](crate::column()) keeps their type.
pub struct Column<W> {
    pub(crate) children: Vec<W>,
    pub(crate) settings: Settings,
}

impl<W> Column<W> {
    /// Reverse vertical placement without changing keyboard traversal order.
    pub(crate) fn reverse(mut self) -> Self {
        self.settings.reverse = true;
        self
    }

    /// Stretch each child to the measured content width of this column.
    pub(crate) fn stretch(mut self) -> Self {
        self.settings.stretch = true;
        self
    }

    /// Sets the maximum width of the [`Column`].
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.settings.max_width = max_width;
        self
    }

    /// Lay out the same child tree horizontally at or above this container width.
    pub(crate) fn row_at(mut self, breakpoint: f32) -> Self {
        self.settings.row_breakpoint = Some(breakpoint);
        self
    }

    /// Sets the horizontal alignment of the contents of the column.
    pub fn align_x(mut self, align: impl Into<Horizontal>) -> Self {
        self.settings.align = align.into().into();
        self
    }
}
