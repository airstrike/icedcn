//! Checkbox and radio menu items.

use super::{Indicator, Item, item};

/// A `MenuCheckboxItem`: shows a check while `checked`; selecting it
/// publishes `on_checked_change` with the flipped value.
pub fn checkbox<'a, Message, W>(
    content: W,
    checked: bool,
    on_checked_change: impl Fn(bool) -> Message,
) -> Item<'a, Message, W> {
    Item {
        on_select: Some(on_checked_change(!checked)),
        indicator: Indicator::Check(checked),
        ..item(content)
    }
}

/// A `MenuRadioItem` for `value`: shows a check while `selected` holds it;
/// selecting it publishes `on_select(value)`.
pub fn radio<'a, Message, V, W>(
    content: W,
    value: V,
    selected: Option<V>,
    on_select: impl Fn(V) -> Message,
) -> Item<'a, Message, W>
where
    V: Eq + Copy,
{
    Item {
        on_select: Some(on_select(value)),
        indicator: Indicator::Check(selected == Some(value)),
        ..item(content)
    }
}
