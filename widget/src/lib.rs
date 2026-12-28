// The native wgpu bind group has a deeply nested Sync bound.
#![cfg_attr(feature = "glyphs", recursion_limit = "256")]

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
mod flex;
#[cfg(feature = "symbols")]
pub mod font;
#[cfg(feature = "glyphs")]
pub mod glyphs;
#[cfg(feature = "highlighter")]
#[path = "markdown/highlighter.rs"]
pub mod highlighter;
pub mod hover;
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
pub mod mouse_area;
pub mod native_select;
pub mod navigation_menu;
pub mod opaque;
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
pub mod segmented;
pub mod select;
pub mod separator;
pub mod sheet;
pub mod sidebar;
pub mod signal;
pub mod size;
pub mod skeleton;
pub mod slider;
#[cfg(feature = "spinner")]
pub mod spinner;
pub mod stack;
mod status_shimmer;
pub mod sticky;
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

pub use iced_widget::component::{Component, component};
pub use iced_widget::space;
pub use iced_widget::{Id, Image, Widget, image, responsive};
pub use iced_widget::{QRCode, qr_code};

pub use accordion::Accordion;
pub use alert::Alert;
pub use alert_dialog::AlertDialog;
pub use aspect_ratio::{AspectRatio, aspect_ratio};
pub use attachment::attachment;
pub use avatar::Avatar;
pub use badge::Badge;
pub use breadcrumb::Breadcrumb;
pub use bubble::bubble;
pub use button::Button;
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
pub use container::Container;
pub use context_menu::ContextMenu;
pub use data_table::data_table;
pub use date_picker::{DatePicker, date_picker};
pub use dialog::Dialog;
pub use drawer::drawer;
pub use dropdown_menu::DropdownMenu;
pub use edit::Platform;
pub use empty::Empty;
pub use field::Field;
#[cfg(feature = "glyphs")]
pub use glyphs::{Glyphs, glyphs};
pub use hover::Hover;
pub use hover_card::HoverCard;
pub use input::Input;
pub use input_group::InputGroup;
pub use input_otp::{InputOtp, input_otp};
pub use item::{Item, Media};
pub use kbd::{Kbd, kbd};
pub use marker::{Marker, marker};
pub use menubar::menubar;
pub use message::message;
pub use motion::{Motion, motion};
pub use mouse_area::MouseArea;
pub use native_select::NativeSelect;
pub use navigation_menu::navigation_menu;
pub use opaque::Opaque;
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
pub use segmented::{Segmented, segmented};
pub use select::Select;
pub use size::Size;
pub use skeleton::Skeleton;
pub use slider::Slider;
pub use stack::Stack;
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
pub fn button<'a, Message, W>(content: W) -> Button<'a, Message, W> {
    button::button(content)
}

/// Create a [`Text`] widget at the default body size of 14 pixels, inheriting its parent's
/// color. See the `text` module for headings, muted text, and other typography helpers.
pub fn text<'a>(content: impl iced_core::text::IntoFragment<'a>) -> Text<'a> {
    Text::new(content).size(text::size::SM)
}

/// Create a [`Column`] with the given children.
pub fn column<W>(children: impl IntoIterator<Item = W>) -> Column<W> {
    Column::with_children(children)
}

/// Create a [`Container`] wrapping the given content.
pub fn container<W>(content: W) -> Container<W> {
    Container::new(content)
}

/// Create a [`Container`] that centers its content (both axes), filling
/// the available space. Mirrors `iced::widget::center` but returns our
/// wrapped Container so the tweak-aware `.style()` is available.
pub fn center<W>(content: W) -> Container<W> {
    Container::new(content).center(iced_core::Length::Fill)
}

/// Create a [`Row`] with the given children.
pub fn row<W>(children: impl IntoIterator<Item = W>) -> Row<W> {
    Row::with_children(children)
}

/// Create a [`Stack`] of the given layers, the first at the bottom.
pub fn stack<W>(children: impl IntoIterator<Item = W>) -> Stack<W> {
    Stack::with_children(children)
}

/// Create an [`Opaque`] that keeps mouse presses on `content` from the
/// layers below it.
pub fn opaque<W>(content: W) -> Opaque<W> {
    Opaque::new(content)
}

/// Create a [`Hover`] showing `top` over `base` while the pointer is over
/// `base`.
pub fn hover<W, V>(base: W, top: V) -> Hover<W, V> {
    Hover::new(base, top)
}

/// Create a [`MouseArea`] that emits messages for the mouse events over
/// `content`.
pub fn mouse_area<'a, Message, W>(content: W) -> MouseArea<'a, Message, W> {
    MouseArea::new(content)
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
pub fn scrollable<'a, Message, W>(content: W) -> scrollable::Scrollable<'a, Message, W> {
    scrollable::scrollable(content)
}

/// Create a [`Table`] with the given table child slots.
pub fn table<W>(children: impl IntoIterator<Item = W>) -> Table<W> {
    table::table(children)
}

/// Create a [`Skeleton`] loading placeholder.
pub fn skeleton() -> Skeleton {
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
pub fn toggle_group<'a, Message, I, W>(items: impl Fn() -> I + 'a) -> ToggleGroup<'a, Message, W>
where
    I: IntoIterator<Item = toggle_group::Item<W>>,
{
    toggle_group::toggle_group(items)
}

/// Create a [`Badge`] with the given content.
pub fn badge<'a, Message, W>(content: W) -> Badge<'a, Message, W> {
    badge::badge(content)
}

/// Create a [`Breadcrumb`] from a list of items.
///
/// Item constructors stay namespaced under [`breadcrumb`] (`breadcrumb::link`,
/// `breadcrumb::page`, `breadcrumb::ellipsis`) — the bare crate-root re-export
/// is the trail builder, not the items.
pub fn breadcrumb<'a, Message, W>(
    items: impl IntoIterator<Item = breadcrumb::Item<Message, W>>,
) -> Breadcrumb<'a, Message, W> {
    breadcrumb::breadcrumb(items)
}

/// Create a horizontal [`Separator`](separator::Separator).
pub fn separator() -> separator::Separator {
    separator::separator()
}

/// Create an off, uncontrolled [`Toggle`] showing `content`.
pub fn toggle<'a, Message, W>(content: W) -> Toggle<'a, Message, W> {
    toggle::toggle(content)
}

/// Create a [`Tooltip`] showing `content` while `trigger` is hovered.
pub fn tooltip<'a, Message, T, C>(trigger: T, content: C) -> Tooltip<'a, Message, T, C> {
    tooltip::tooltip(trigger, content)
}

/// Create a [`Pagination`] from its items, in order.
pub fn pagination<W>(items: impl IntoIterator<Item = W>) -> Pagination<W> {
    pagination::pagination(items)
}

/// Create an uncontrolled radio group using the current selection and disabled state.
pub fn radio_group<'a, Message, W: Into<View<'a, Message>>>(
    body: impl Fn(&radio::group::Handle) -> W + 'a,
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

pub use alert_dialog::alert_dialog;

pub use toast::toaster;

/// Create an [`Alert`].
pub fn alert<'a>() -> Alert<'a> {
    alert::alert()
}

/// Create an [`Avatar`] from an optional image handle.
///
/// Pass `None` to always render the fallback content; pass an image handle
/// to render the image clipped to a circle. See the `avatar` module for
/// the runtime image-load deviation note.
pub fn avatar<'a, 'h>(image: impl Into<Option<&'h iced_widget::image::Handle>>) -> Avatar<'a> {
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

pub use collapsible::collapsible;

pub use tabs::tabs;

pub use dialog::dialog;

pub use sheet::sheet;

pub use sticky::sticky;

/// Create a [`Progress`] bar with the given value (0..=100).
pub fn progress<'a, Message: 'a>(value: f32) -> Progress<'a, Message> {
    progress::progress(value)
}

/// Create a [`Field`] wrapping the given input content.
pub fn field<W>(content: W) -> Field<W> {
    field::field(content)
}

/// Create an [`Empty`] state root.
pub fn empty() -> Empty {
    empty::empty()
}

/// Create an [`Item`] from children.
pub fn item<W>(children: impl IntoIterator<Item = W>) -> Item<W> {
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

pub use popover::popover;

pub use dropdown_menu::dropdown_menu;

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
pub fn reveal<T, C>(trigger: T, content: C) -> Reveal<T, C> {
    reveal::reveal(trigger, content)
}

/// Create a [`HoverCard`] showing `content` while `trigger` is hovered.
pub fn hover_card<'a, Message, T, C>(trigger: T, content: C) -> HoverCard<'a, Message, T, C> {
    hover_card::hover_card(trigger, content)
}

pub use context_menu::context_menu;
