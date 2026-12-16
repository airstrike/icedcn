//! SidebarSeparator: horizontal rule with mx-2 (8px horizontal margin)

use crate::container::Container;
use iced_core::Length::Fill;
use iced_core::Padding;
use iced_widget::{Rule, rule};
use icedcn_core::Theme;

/// Create a sidebar separator.
///
/// A horizontal rule with 8px horizontal margin (mx-2), using the
/// theme's border color.
pub fn separator() -> Container<Rule<'static, Theme>> {
    Container::new(rule::horizontal(1))
        .width(Fill)
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: 8.0,
            right: 8.0,
        })
}
