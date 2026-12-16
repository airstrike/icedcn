//! SidebarMenuSkeleton: loading placeholder, h-8, rounded-md, muted bg

use crate::container::Container;
use iced_core::Length::Fill;
use iced_widget::{Space, space};
use icedcn_core::radius;
use icedcn_core::theme::container::Style;
use icedcn_core::{Border, Theme};

/// Create a sidebar menu skeleton.
///
/// A loading placeholder with h-8 (32px) height, rounded-md corners,
/// and muted background. Used as a shimmer/placeholder while menu
/// items are loading.
pub fn menu_skeleton() -> Container<Space> {
    Container::new(space::horizontal())
        .width(Fill)
        .height(32)
        .style(|theme: &Theme| Style {
            background: Some(theme.muted.base.into()),
            border: Border {
                radius: radius::MD.into(),
                ..Border::default()
            },
            ..Style::default()
        })
}
