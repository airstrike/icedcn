//! SidebarHeader: flex col, gap-2 (8px), p-2 (8px)

use crate::column::Column;
use crate::compose::View;
use iced_core::Length::Fill;

/// Create a sidebar header.
///
/// A vertical column with 8px spacing and 8px padding, used at the top
/// of a sidebar for branding, search, or navigation controls.
pub fn header<'a, Message: 'a>(
    children: impl IntoIterator<Item = View<'a, Message>>,
) -> Column<View<'a, Message>> {
    Column::with_children(children)
        .width(Fill)
        .spacing(8)
        .padding(8)
}
