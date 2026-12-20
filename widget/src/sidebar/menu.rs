//! SidebarMenu and SidebarMenuItem

pub mod button;
pub mod sub;

mod action;
mod badge;
mod skeleton;

pub use action::{Action, action};
pub use badge::badge;
pub use button::{Button, button};
pub use skeleton::skeleton;
pub use sub::sub;

use crate::column::Column;
use crate::row::Row;
use iced_core::Length::Fill;

/// Create a sidebar menu.
///
/// A full-width column with adjacent rows, serving as a list
/// container for menu items.
pub fn menu<W>(children: impl IntoIterator<Item = W>) -> Column<W> {
    Column::with_children(children).width(Fill)
}

/// Create a sidebar menu item.
///
/// A row wrapper with full width, containing the item's content.
pub fn item<W>(children: impl IntoIterator<Item = W>) -> Row<W> {
    Row::with_children(children).width(Fill)
}
