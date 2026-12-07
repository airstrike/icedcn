use iced_core as core;

pub mod accordion;
pub mod alert;
pub mod alert_dialog;
pub mod animation;
pub mod aspect_ratio;
pub mod attachment;
pub mod avatar;
pub mod badge;
pub mod breadcrumb;
pub mod bubble;
pub mod button;
pub mod calendar;
pub mod carousel;
#[cfg(feature = "chart")]
pub mod chart;
pub mod checkbox;
pub mod code_block;
pub mod collapsible;
pub mod column;
pub mod combobox;
pub mod command;
pub mod compose;
pub mod container;
pub mod context_menu;
pub mod data_table;
pub mod date_picker;
pub mod dialog;
pub mod drawer;
pub mod dropdown_menu;
mod edit;
pub mod empty;
pub mod field;
#[cfg(feature = "symbols")]
pub mod font;
#[cfg(feature = "highlighter")]
#[path = "markdown/highlighter.rs"]
pub mod highlighter;
pub mod hover_card;
mod icon;
pub mod input;
pub mod input_group;
pub mod input_otp;
pub mod item;
pub mod kbd;
#[cfg(feature = "markdown")]
pub mod markdown;
pub mod marker;
pub mod menu;
pub mod menubar;
pub mod message;
pub mod motion;
pub mod native_select;
pub mod navigation_menu;
pub mod operation;
pub mod pagination;
pub mod popover;
pub mod progress;
pub mod questionnaire;
pub mod radio;
pub mod resizable;
pub mod reveal;
pub mod rich_text;
pub mod row;
pub mod rule;
pub mod scroll_area;
pub mod scrollable;
pub mod scroller;
pub mod select;
pub mod separator;
pub mod sheet;
pub mod sidebar;
pub mod size;
pub mod skeleton;
pub mod slider;
#[cfg(feature = "spinner")]
pub mod spinner;
pub mod status_marker;
mod status_shimmer;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod text;
pub mod text_input;
pub mod textarea;
pub mod toast;
pub mod toggle;
pub mod toggle_group;
pub mod tooltip;
pub mod trace;
pub mod weight;

pub use iced_widget::space;
pub use iced_widget::{QRCode, qr_code};

pub use accordion::Accordion;
pub use alert::Alert;
pub use alert_dialog::AlertDialog;
pub use aspect_ratio::AspectRatio;
pub use attachment::attachment;
pub use avatar::Avatar;
pub use badge::Badge;
pub use breadcrumb::Breadcrumb;
pub use bubble::bubble;
pub use button::Button;
pub use button::ButtonGroup;
pub use calendar::{Calendar, calendar};
pub use carousel::carousel;
#[cfg(feature = "chart")]
pub use chart::chart;
pub use checkbox::Checkbox;
pub use code_block::{CodeBlock, code_block};
pub use collapsible::Collapsible;
pub use column::Column;
pub use combobox::Combobox;
pub use command::command;
pub use compose::{Compose, Inherited, View};
pub use context_menu::ContextMenu;
pub use data_table::data_table;
pub use date_picker::{DatePicker, date_picker};
pub use dialog::Dialog;
pub use drawer::drawer;
pub use dropdown_menu::DropdownMenu;
pub use edit::Platform;
pub use empty::Empty;
pub use field::Field;
pub use hover_card::HoverCard;
pub use input::Input;
pub use input_group::InputGroup;
pub use input_otp::{InputOtp, input_otp};
pub use item::{Item, Media};
pub use kbd::Kbd;
pub use menubar::menubar;
pub use message::message;
pub use motion::{Motion, motion};
pub use native_select::NativeSelect;
pub use navigation_menu::navigation_menu;
pub use pagination::Pagination;
pub use popover::Popover;
pub use progress::Progress;
pub use questionnaire::questionnaire;
pub use radio::Radio;
pub use resizable::resizable;
pub use reveal::Reveal;
pub use rich_text::{RichText, Span, rich_text, span};
pub use row::Row;
pub use scroll_area::scroll_area;
pub use scroller::scroller;
pub use select::Select;
pub use size::Size;
pub use skeleton::Skeleton;
pub use slider::Slider;
pub use status_marker::{StatusMarker, status_marker};
pub use switch::Switch;
pub use table::Table;
pub use tabs::Tabs;
pub use text::Text;
pub use textarea::Textarea;
pub use toggle::Toggle;
pub use toggle_group::ToggleGroup;
pub use tooltip::Tooltip;
pub use trace::trace;
pub use weight::Weight;

/// Create a [`Button`] with the given content and default style.
pub fn button<'a, Message: Clone + 'a>(
    content: impl Into<View<'a, Message>>,
) -> Button<'a, Message> {
    button::button(content)
}

/// Create a [`Text`] widget at the default body size of 14 pixels, inheriting its parent's
/// color. See the `text` module for headings, muted text, and other typography helpers.
pub fn text<'a>(content: impl iced_core::text::IntoFragment<'a>) -> Text<'a> {
    Text::new(content).size(text::size::SM)
}

/// Create a [`Column`] with the given children.
pub fn column<'a, Message: 'a>(
    children: impl IntoIterator<Item = compose::View<'a, Message>>,
) -> Column<'a, Message> {
    Column::with_children(children)
}

/// Create a [`Container`] wrapping the given content.
pub fn container<'a, Message: 'a>(
    content: impl Into<View<'a, Message>>,
) -> container::Container<'a, Message> {
    container::Container::new(content)
}

/// Create a [`Container`] that centers its content (both axes), filling
/// the available space. Mirrors `iced::widget::center` but returns our
/// wrapped Container so the tweak-aware `.style()` is available.
pub fn center<'a, Message: 'a>(
    content: impl Into<View<'a, Message>>,
) -> container::Container<'a, Message> {
    container::Container::new(content).center(iced_core::Length::Fill)
}

/// Create a [`Row`] with the given children.
pub fn row<'a, Message: 'a>(
    children: impl IntoIterator<Item = compose::View<'a, Message>>,
) -> Row<'a, Message> {
    Row::with_children(children)
}

/// Create an uncontrolled, nova-styled [`Slider`] over `range`.
pub fn slider<'a, T, Message>(range: std::ops::RangeInclusive<T>) -> Slider<'a, T, Message>
where
    T: Copy + From<u8> + PartialOrd,
    Message: Clone,
{
    slider::slider(range)
}

/// Create a [`scrollable::Scrollable`] wrapping the given content. The
/// project-wide default style is the thin invisible-rail spec from
/// the `default` fn in core's theme/scrollable — 1px transparent rail,
/// 2px scroller at faint `palette.muted.foreground` alpha. Variant
/// overrides via `.class(theme::scrollable::Hidden)` and friends.
pub fn scrollable<'a, Message: 'a>(
    content: impl Into<View<'a, Message>>,
) -> scrollable::Scrollable<'a, Message> {
    scrollable::scrollable(content)
}

/// Create a [`Table`] with the given table child slots.
pub fn table<'a, Message: 'a, C>(children: impl IntoIterator<Item = C>) -> Table<'a, Message>
where
    C: Into<View<'a, Message>>,
{
    table::table(children)
}

/// Create a [`Skeleton`] loading placeholder.
pub fn skeleton<'a, Message: 'a>() -> Skeleton<'a, Message> {
    skeleton::skeleton()
}

/// Create a [`Radio`] for `value`, selected when `selected` holds it.
pub fn radio<'a, Message, V>(
    label: impl Into<String>,
    value: V,
    selected: Option<V>,
    on_click: impl Fn(V) -> Message,
) -> Radio<'a, Message>
where
    Message: Clone + 'a,
    V: Eq + Copy,
{
    radio::radio(label, value, selected, on_click)
}

/// Create an uncontrolled, single-mode [`ToggleGroup`] of the items
/// `items` builds.
pub fn toggle_group<'a, Message, I>(items: impl Fn() -> I + 'a) -> ToggleGroup<'a, Message>
where
    I: IntoIterator<Item = toggle_group::Item<'a, Message>>,
{
    toggle_group::toggle_group(items)
}

/// Create a [`Badge`] with the given content.
pub fn badge<'a, Message: 'a>(content: impl Into<View<'a, Message>>) -> Badge<'a, Message> {
    badge::badge(content)
}

/// Create a [`Breadcrumb`] from a list of items.
///
/// Item constructors stay namespaced under [`breadcrumb`] (`breadcrumb::link`,
/// `breadcrumb::page`, `breadcrumb::ellipsis`) — the bare crate-root re-export
/// is the trail builder, not the items.
pub fn breadcrumb<'a, Message: 'a>(
    items: impl IntoIterator<Item = breadcrumb::Item<'a, Message>>,
) -> Breadcrumb<'a, Message> {
    breadcrumb::breadcrumb(items)
}

/// Create a horizontal [`Separator`](separator::Separator).
pub fn separator() -> separator::Separator {
    separator::separator()
}

/// Create a [`Kbd`] showing `content`.
pub fn kbd<'a, Message: 'a>(content: impl Into<View<'a, Message>>) -> Kbd<'a, Message> {
    kbd::kbd(content)
}

/// Create an off, uncontrolled [`Toggle`] showing `content`.
pub fn toggle<'a, Message: 'a>(content: impl Into<View<'a, Message>>) -> Toggle<'a, Message> {
    toggle::toggle(content)
}

/// Create a [`Tooltip`] showing `content` while `trigger` is hovered.
pub fn tooltip<'a, Message: 'a>(
    trigger: impl Into<View<'a, Message>>,
    content: impl Into<View<'a, Message>>,
) -> Tooltip<'a, Message> {
    tooltip::tooltip(trigger, content)
}

/// Create a [`Pagination`] from its items, in order.
pub fn pagination<'a, Message: 'a>(
    items: impl IntoIterator<Item = View<'a, Message>>,
) -> Pagination<'a, Message> {
    pagination::pagination(items)
}

/// Create an uncontrolled [`radio::Group`] whose content is built by
/// `body` from a [`radio::group::Handle`].
pub fn radio_group<'a, Message>(
    body: impl Fn(&radio::group::Handle) -> View<'a, Message> + 'a,
) -> radio::Group<'a, Message> {
    radio::group(body)
}

/// Create an uncontrolled [`NativeSelect`] over `items`, showing the first.
pub fn native_select<'a, Message>(
    items: impl IntoIterator<Item = native_select::Item<'a>>,
) -> NativeSelect<'a, Message> {
    native_select::native_select(items)
}

/// Create an empty, uncontrolled [`Textarea`] showing `placeholder`.
pub fn textarea<'a, Message>(placeholder: impl Into<String>) -> Textarea<'a, Message> {
    textarea::textarea(placeholder)
}

/// Create an [`InputGroup`] around `control`, an Input or a Textarea.
pub fn input_group<'a, Message>(
    control: impl Into<input_group::Control<'a, Message>>,
) -> InputGroup<'a, Message> {
    input_group::input_group(control)
}

/// Create a closed, uncontrolled [`AlertDialog`]: `trigger` builds what
/// sits in place, `content` the panel shown while open.
pub fn alert_dialog<'a, Message>(
    trigger: impl Fn(&alert_dialog::Handle) -> View<'a, Message> + 'a,
    content: impl Fn(&alert_dialog::Handle) -> View<'a, Message> + 'a,
) -> AlertDialog<'a, Message> {
    alert_dialog::alert_dialog(trigger, content)
}

/// Create a [`toast::Toaster`] showing the toasts raised inside `content`.
pub fn toaster<'a, Message: 'a>(
    content: impl Into<View<'a, Message>>,
) -> toast::Toaster<'a, Message> {
    toast::toaster(content)
}

/// Create an [`Alert`].
pub fn alert<'a, Message: 'a>() -> Alert<'a, Message> {
    alert::alert()
}

/// Constrain `content` to a width-to-height ratio with an [`AspectRatio`] widget.
pub fn aspect_ratio<'a, Message: 'a>(
    content: impl Into<View<'a, Message>>,
    ratio: f32,
) -> AspectRatio<'a, Message> {
    aspect_ratio::aspect_ratio(content, ratio)
}

/// Create an [`Avatar`] from an optional image handle.
///
/// Pass `None` to always render the fallback content; pass an image handle
/// to render the image clipped to a circle. See the `avatar` module for
/// the runtime image-load deviation note.
pub fn avatar<'a, Message: 'a>(
    image: impl Into<Option<iced_widget::image::Handle>>,
) -> Avatar<'a, Message> {
    avatar::avatar(image)
}

/// Create an empty [`Input`] with the given placeholder.
pub fn input<'a, Message: Clone + 'a>(
    placeholder: impl iced_core::text::IntoFragment<'a>,
) -> Input<'a, Message> {
    input::input(placeholder)
}

/// Create an unchecked, uncontrolled [`Checkbox`].
pub fn checkbox<'a, Message: 'a>() -> Checkbox<'a, Message> {
    checkbox::checkbox()
}

/// Create a closed, uncontrolled [`Collapsible`] whose content is built by
/// `body` from a [`collapsible::Handle`].
pub fn collapsible<'a, Message>(
    body: impl Fn(&collapsible::Handle) -> View<'a, Message> + 'a,
) -> Collapsible<'a, Message> {
    collapsible::collapsible(body)
}

/// Create uncontrolled [`Tabs`] whose content is built by `body` from a
/// [`tabs::Handle`].
pub fn tabs<'a, Message>(
    body: impl Fn(&tabs::Handle) -> View<'a, Message> + 'a,
) -> Tabs<'a, Message> {
    tabs::tabs(body)
}

/// Create a closed, uncontrolled [`Dialog`]: `trigger` builds what sits in
/// place, `content` the panel shown while open.
pub fn dialog<'a, Message>(
    trigger: impl Fn(&dialog::Handle) -> View<'a, Message> + 'a,
    content: impl Fn(&dialog::Handle) -> View<'a, Message> + 'a,
) -> Dialog<'a, Message> {
    dialog::dialog(trigger, content)
}

/// Create a closed, uncontrolled [`sheet::Sheet`] sliding in from the right.
pub fn sheet<'a, Message>(
    trigger: impl Fn(&dialog::Handle) -> View<'a, Message> + 'a,
    content: impl Fn(&dialog::Handle) -> View<'a, Message> + 'a,
) -> sheet::Sheet<'a, Message> {
    sheet::sheet(trigger, content)
}

/// Create a [`Progress`] bar with the given value (0..=100).
pub fn progress<'a, Message: 'a>(value: f32) -> Progress<'a, Message> {
    progress::progress(value)
}

/// Create a [`Field`] wrapping the given input content.
pub fn field<'a, Message: 'a>(content: impl Into<View<'a, Message>>) -> Field<'a, Message> {
    field::field(content)
}

/// Create an [`Empty`] state root.
pub fn empty<'a, Message: 'a>() -> Empty<'a, Message> {
    empty::empty()
}

/// Create an [`Item`] from children.
pub fn item<'a, Message: 'a>(
    children: impl IntoIterator<Item = View<'a, Message>>,
) -> Item<'a, Message> {
    item::item(children)
}

/// Create an off, uncontrolled [`Switch`].
pub fn switch<'a, Message: 'a>() -> Switch<'a, Message> {
    switch::switch()
}

/// Create a [`Spinner`].
#[cfg(feature = "spinner")]
pub fn spinner<'a>() -> spinner::Spinner<'a> {
    spinner::Spinner::new()
}

pub use accordion::accordion;

/// Create a closed, uncontrolled [`Popover`]: `trigger` builds what sits in
/// place, `content` the panel shown next to it while open.
pub fn popover<'a, Message>(
    trigger: impl Fn(&popover::Handle) -> View<'a, Message> + 'a,
    content: impl Fn(&popover::Handle) -> View<'a, Message> + 'a,
) -> Popover<'a, Message> {
    popover::popover(trigger, content)
}

/// Create a closed, uncontrolled [`DropdownMenu`]: `trigger` builds what
/// sits in place, `content` the menu shown while open.
pub fn dropdown_menu<'a, Message>(
    trigger: impl Fn(&popover::Handle) -> View<'a, Message> + 'a,
    content: impl Fn(&popover::Handle) -> View<'a, Message> + 'a,
) -> DropdownMenu<'a, Message> {
    dropdown_menu::dropdown_menu(trigger, content)
}

/// Create an uncontrolled [`Select`] over `entries`.
pub fn select<'a, Message>(
    entries: impl IntoIterator<Item = select::Entry<'a>>,
) -> Select<'a, Message> {
    select::select(entries)
}

/// Create an uncontrolled [`Combobox`] over `items`.
pub fn combobox<'a, Message>(
    items: impl IntoIterator<Item = impl Into<std::borrow::Cow<'a, str>>>,
) -> Combobox<'a, Message> {
    combobox::combobox(items)
}

/// Create a [`Reveal`] floating `content` over `trigger`'s top-right
/// corner while `trigger` is hovered.
pub fn reveal<'a, Message: 'a>(
    trigger: impl Into<View<'a, Message>>,
    content: impl Into<View<'a, Message>>,
) -> Reveal<'a, Message> {
    reveal::reveal(trigger, content)
}

/// Create a [`HoverCard`] showing `content` while `trigger` is hovered.
pub fn hover_card<'a, Message>(
    trigger: impl Into<View<'a, Message>>,
    content: impl Into<View<'a, Message>>,
) -> HoverCard<'a, Message> {
    hover_card::hover_card(trigger, content)
}

/// Create a [`ContextMenu`]: `trigger` builds the area a right press opens
/// it in, `content` the menu.
pub fn context_menu<'a, Message>(
    trigger: impl Fn(&popover::Handle) -> View<'a, Message> + 'a,
    content: impl Fn(&popover::Handle) -> View<'a, Message> + 'a,
) -> ContextMenu<'a, Message> {
    context_menu::context_menu(trigger, content)
}
