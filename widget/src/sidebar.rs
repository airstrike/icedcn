//! Sidebars, navigation items, and controls for expanding or collapsing the layout.

mod content;
mod footer;
pub mod group;
mod header;
mod input;
mod inset;
pub mod menu;
mod provider;
pub mod rail;
mod separator;
mod state;
mod trigger;
pub(crate) mod viewport;

pub use content::content;
pub use footer::footer;
pub use group::group;
pub use header::header;
pub use input::input;
pub use inset::main;
pub use menu::menu;
pub use provider::{Handle, Provider, provider};
pub use rail::{RAIL_WIDTH, Rail, rail};
pub use separator::separator;
pub use state::{Collapsible, Side, WIDTH, WIDTH_ICON, WIDTH_MOBILE};
pub use trigger::trigger;

use crate::container::Container;
use iced_core::Length::{Fill, Fit};
use icedcn_core::theme::sidebar;

/// A sidebar flush against the window edge.
pub fn fixed<W>(content: W) -> Container<W> {
    Container::new(content)
        .width(Fit)
        .height(Fill)
        .style(sidebar::default)
}

/// A sidebar floating with margin, rounded corners, border, and shadow.
pub fn floating<W>(content: W) -> Container<W> {
    Container::new(content).style(sidebar::floating)
}

/// An inset sidebar — no border on the sidebar itself; the content area
/// ([`main`] styled with `container::SidebarInset`) carries the
/// rounded/border/shadow chrome.
pub fn inset<W>(content: W) -> Container<W> {
    Container::new(content).style(sidebar::inset)
}
