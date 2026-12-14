pub mod item;

use iced_widget::overlay::menu::{self, Catalog, Style, StyleFn};

use super::Theme;

impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> StyleFn<'a, Self> {
        Box::new(|theme| {
            let mut style = menu::default(theme.iced_theme());
            if let Some(radii) = theme.radii {
                style.border.radius = radii.overlay.into();
            }
            if theme.controls.is_some() {
                style.background = theme.popover.base.into();
                style.border.color = theme.popover.border.into();
                style.text_color = theme.popover.foreground.into();
                style.selected_background = theme.accent.base.into();
                style.selected_text_color = theme.accent.foreground.into();
            }
            style
        })
    }

    fn style(&self, class: &StyleFn<'_, Self>) -> Style {
        class(self)
    }
}
