//! Select trigger colors for the field, hover, disabled, and invalid states.
//! Its menu uses [`popover::content`](super::popover::content) and the
//! [`menu::item`](super::menu::item) rows.

use iced_widget::button::{Status, Style};

use super::Theme;
use crate::{Border, Color, radius};

/// The look of a select trigger: `.style(select::Invalid)` on a select.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Variant {
    /// A plain trigger.
    #[default]
    Default,
    /// An invalid field: a destructive border.
    Invalid,
}

pub use crate::theme::variant::Invalid;

impl From<Invalid> for Variant {
    fn from(_: Invalid) -> Self {
        Variant::Invalid
    }
}

/// A select trigger's surface for its status.
pub fn trigger(theme: &Theme, status: Status, variant: Variant) -> Style {
    if theme.controls.is_some() {
        use super::field;
        let state = match (status, variant) {
            (Status::Disabled, _) => field::Status::Disabled,
            (_, Variant::Invalid) => field::Status::Invalid,
            (Status::Active, Variant::Default) => field::Status::Rest,
            (Status::Hovered, Variant::Default) => field::Status::Hovered,
            (Status::Pressed, Variant::Default) => field::Status::Pressed,
        };
        let (fill, border) = field::surface(theme, state, radius::LG, 1.);
        return Style {
            background: Some(fill.into()),
            text_color: if state == field::Status::Disabled {
                theme.muted.foreground
            } else {
                theme.neutral.foreground
            }
            .into(),
            border: border.into(),
            ..Style::default()
        };
    }
    let is_dark = theme.neutral.base.l < 0.5;
    let input_a = theme.input.a;

    let background = match (is_dark, status) {
        (true, Status::Hovered | Status::Pressed) => theme.input.alpha(input_a * 0.5),
        (true, Status::Active | Status::Disabled) => theme.input.alpha(input_a * 0.3),
        (false, _) => Color::TRANSPARENT,
    };

    let border = match (variant, is_dark) {
        (Variant::Default, _) => theme.input,
        (Variant::Invalid, false) => theme.destructive.base,
        (Variant::Invalid, true) => theme.destructive.base.alpha(0.5),
    };

    let style = Style {
        background: Some(background.into()),
        text_color: theme.neutral.foreground.into(),
        border: Border {
            radius: theme.control_radius(radius::LG).into(),
            width: 1.0,
            color: border.over(background),
        }
        .into(),
        ..Style::default()
    };

    match status {
        Status::Disabled => Style {
            background: Some(background.scale_alpha(0.5).into()),
            text_color: style.text_color.scale_alpha(0.5),
            border: iced_core::Border {
                color: style.border.color.scale_alpha(0.5),
                ..style.border
            },
            ..style
        },
        Status::Active | Status::Hovered | Status::Pressed => style,
    }
}
