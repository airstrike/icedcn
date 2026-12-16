//! SidebarFooter: flex col, gap-2 (8px), p-2 (8px)

use crate::column::Column;
use iced_core::Length::Fill;

/// Create a sidebar footer.
///
/// A vertical column with 8px spacing and 8px padding, used at the bottom
/// of a sidebar for user info, settings, or actions.
pub fn footer<W>(children: impl IntoIterator<Item = W>) -> Column<W> {
    Column::with_children(children)
        .width(Fill)
        .spacing(8)
        .padding(8)
}
