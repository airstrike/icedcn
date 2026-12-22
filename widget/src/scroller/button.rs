//! The default end control: a round button with the caller's icon.
use crate::View;
use crate::button::{self, button};
use iced_widget::button::{Status, StyleFn};
use icedcn_core::Theme;
use icedcn_core::theme::button::secondary;

pub(super) fn end<'a, Message, Icon>(
    icon: impl Fn(f32) -> Icon,
    press: Message,
) -> button::Button<'a, Message, Icon>
where
    Message: Clone + 'a,
    Icon: Into<View<'a, Message>>,
{
    let style: StyleFn<'static, Theme> = Box::new(|theme, status| {
        let mut style = secondary(theme, status);
        // Surface colors can be translucent. Over the page's own color the
        // fill and its border hide the rows below.
        let page = theme.neutral.base;
        let fill = if matches!(status, Status::Hovered | Status::Pressed) {
            theme.muted.base.over(page)
        } else {
            page
        };
        style.background = Some(fill.into());
        style.border.color = theme.neutral.border.over(fill);
        style.border.width = 1.;
        style.text_color = theme.neutral.foreground;
        style.into()
    });
    button(icon(16.))
        .rounded()
        .height(28)
        .square()
        .translate(false)
        .style(style)
        .on_press(press)
}
