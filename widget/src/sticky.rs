//! Content that stays in view while its scrollable moves, like CSS
//! `position: sticky`.
//!
//! ```ignore
//! use icedcn::widget::{column, scrollable, sticky};
//!
//! scrollable(column![sticky(header, 0), article])
//! ```

use iced_core::{Element, Pixels, Rectangle, Vector};
use iced_widget::{Float, Renderer, float};
use icedcn_core::Theme;

/// Keep `content` at least `top` below the top of the visible area of the
/// scrollable around it.
///
/// It is laid out in place and takes its room there. Once the scrollable
/// moves it past `top`, it is drawn shifted down by the difference, over the
/// widgets after it, and takes the pointer first. Unlike CSS, it is not held
/// inside its parent's box: it stays in view to the end of the scrollable.
pub fn sticky<'a, Message: 'a>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    top: impl Into<Pixels>,
) -> Float<'a, Element<'a, Message, Theme, Renderer>, Theme> {
    let top = top.into().0;
    float(content.into()).translate(move |bounds: Rectangle, viewport: Rectangle| {
        Vector::new(0.0, (viewport.y + top - bounds.y).max(0.0))
    })
}
