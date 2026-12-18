//! Catalog impl bridging our `Theme` into the vendored checkbox widget.
//! Mirrors the role of `text_input::element`.
//!
//! The cross-crate flow for `.style(...)`:
//!
//! 1. User writes `checkbox(...).style(Default + bg(..))` (the variants
//!    and `Spec` live in core).
//! 2. The wrapper's `.style()` takes `impl Into<StyleFn>` from core — those
//!    `From` impls live in `icedcn_core` (orphan rule: `From<Default> for
//!    StyleFn` works because both types are local to core).
//! 3. The stored core StyleFn produces a core `Style` with `ring` populated.
//! 4. At conversion time, the wrapper composes a widget `StyleFn` that calls
//!    the core StyleFn and runs `from_core` to land in the vendored widget's
//!    `Style`, preserving the ring across the crate boundary.
//!
//! This module owns step 4's bridge plus the default Catalog impl used when
//! the user calls no `.style(...)` at all. `Status` is the same type in both
//! crates (the vendored module re-exports core's), so no Status conversion is
//! needed.

use std::sync::LazyLock;

use iced_core::svg::{Handle, Renderer as _, Svg};
use iced_core::text::mark;
use iced_core::{Color, Rectangle};
use iced_widget::Renderer;
use icedcn_core::Theme;
use icedcn_core::theme::checkbox;

use super::widget;

// Lucide Check: the Nova indicator is14px, with a2px stroke in a24px viewBox.
static CHECK: LazyLock<Handle> = LazyLock::new(|| {
    Handle::from_memory(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#)
});

pub(super) fn check(renderer: &mut Renderer, bounds: Rectangle, color: Color, viewport: Rectangle) {
    let size = bounds.height * 0.875;
    let mark = Rectangle {
        x: bounds.center_x() - size / 2.0,
        y: bounds.center_y() - size / 2.0,
        width: size,
        height: size,
    };
    renderer.draw_svg(Svg::new(CHECK.clone()).color(color), mark, viewport);
}

/// Convert our OKLCH-native core `Style` into the vendored widget's `Style`.
/// Preserves `ring` end-to-end (the iced bridge would silently drop it
/// because iced's Style has no halo field).
pub(crate) fn from_core(s: checkbox::Style) -> widget::Style {
    widget::Style {
        background: s.background.into(),
        icon_color: s.icon_color.into(),
        border: s.border.into(),
        text_color: s.text_color.map(Into::into),
        ring: s.ring.map(|r| widget::Ring {
            color: r.color.into(),
            width: r.width,
        }),
    }
}

/// Default styling: nova `size-4` box via our OKLCH-native resolver.
fn default(theme: &Theme, status: widget::Status) -> widget::Style {
    from_core(checkbox::default(theme, status))
}

impl widget::Catalog for Theme {
    type Class<'a> = widget::StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(default)
    }

    fn style(&self, class: &Self::Class<'_>, status: widget::Status) -> widget::Style {
        class(self, status)
    }

    fn focused(&self, mut style: widget::Style) -> widget::Style {
        if style.ring.is_none() {
            style.border.color = self.neutral.ring.into();
            style.ring = Some(widget::Ring {
                color: self.neutral.ring.alpha(0.5).into(),
                width: 3.0,
            });
        }
        style
    }

    fn delegated(&self, mut style: widget::Style, is_checked: bool) -> widget::Style {
        style.ring = None;
        style.border.color = if is_checked {
            self.primary.base.into()
        } else {
            self.input.into()
        };
        style
    }

    fn selection(&self) -> iced_core::Color {
        Theme::selection(self)
    }

    fn marks(&self) -> mark::Style {
        Theme::marks(self)
    }
}
