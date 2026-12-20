//! SidebarInset — main content area paired with a sidebar.
//!
//! Use [`main`] for content alongside a sidebar. Styled with `container::SidebarInset`, it
//! takes the rounded surface used with an [`inset`](super::inset) sidebar.

use crate::container::Container;
use iced_core::Length::Fill;

/// Create a sidebar inset content area (baseline).
///
/// The main content area next to the sidebar. Takes full width and
/// height (flex-1 equivalent), used as the primary content region with
/// `fixed` and `floating` sidebars.
pub fn main<W>(content: W) -> Container<W> {
    Container::new(content).width(Fill).height(Fill)
}
