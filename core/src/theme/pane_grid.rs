//! Pane grid styling

pub use iced_widget::pane_grid::{Catalog, Highlight, Line, Style, StyleFn};

use iced_core::Border;

use super::Theme;

impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> <Self as Catalog>::Class<'a> {
        Box::new(default)
    }

    fn style(&self, class: &<Self as Catalog>::Class<'_>) -> Style {
        class(self)
    }
}

/// Splits and drop targets in the primary color.
pub fn default(theme: &Theme) -> Style {
    let primary = theme.primary.base;
    let line = Line {
        color: primary.into(),
        width: 2.0,
    };

    Style {
        hovered_region: Highlight {
            background: primary.alpha(0.5).into(),
            border: Border {
                color: primary.into(),
                width: 2.0,
                radius: 0.0.into(),
            },
        },
        picked_split: line,
        hovered_split: line,
    }
}
