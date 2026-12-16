//! A window-edge panel that supports touch dismissal.
use crate::compose::View;
pub use crate::dialog::Side;
use crate::dialog::{Dialog, Handle, Placement};
pub use crate::sheet::header;

/// Open a bottom drawer. Use `.side(..)` to choose another edge.
pub fn drawer<'a, Message, T: Into<View<'a, Message>>, C: Into<View<'a, Message>>>(
    trigger: impl Fn(&Handle) -> T + 'a,
    content: impl Fn(&Handle) -> C + 'a,
) -> Dialog<'a, Message> {
    Dialog::new(trigger, content, Placement::Side(Side::Bottom))
        .drawer(0.8)
        .show_close_button(false)
}
/// Bottom actions, padded and stacked at the end of the drawer.
pub fn footer<W>(actions: impl IntoIterator<Item = W>) -> crate::Column<W> {
    use iced_core::Length::Fill;
    crate::Column::with_children(actions)
        .width(Fill)
        .spacing(8)
        .padding(16)
}
