//! A text control and its addons in a shared bordered field.
//!
//! An Input (or a Textarea) and its addons inside one bordered field. The
//! group paints the Input's surface and focus ring around everything, and
//! strips the control's own:
//!
//! ```ignore
//! use icedcn::widget::{input, input_group};
//!
//! input_group(input("Search..."))
//!     .addon(input_group::addon(icon::search()))
//!     .addon(input_group::addon("12 results").align(input_group::Align::InlineEnd))
//! ```
//!
//! # Variants
//!
//! Apply `.style(input::Invalid)` to the group to mark the whole field as invalid.

pub(crate) mod widget;

use iced_core::Length::Fill;
use iced_core::alignment::{Horizontal, Vertical};
use iced_core::{Alignment, Element, Padding, Pixels};
use iced_widget::{Renderer, Widget};
use iced_widget::{container, text_editor};
use icedcn_core::Theme;
use icedcn_core::theme;
use icedcn_core::theme::input_group::{control, textarea};
use icedcn_core::theme::text_input::{Default, StyleFn};

use crate::button::{self, Button};
use crate::column::Column;
use crate::compose::{Compose, Inherited, View};
use crate::container::Container;
use crate::input::Input;
use crate::row::Row;
use crate::signal::{self, Press};
use crate::text::{self, Text};
use crate::textarea::Textarea;
use crate::{Size, Weight};

/// The field an [`InputGroup`] is built around.
pub enum Control<'a, Message> {
    /// An `InputGroupInput`.
    Input(Input<'a, Message>),
    /// An `InputGroupTextarea`.
    Textarea(Textarea<'a, Message>),
}

impl<'a, Message> From<Input<'a, Message>> for Control<'a, Message> {
    fn from(input: Input<'a, Message>) -> Self {
        Self::Input(input)
    }
}

impl<'a, Message> From<Textarea<'a, Message>> for Control<'a, Message> {
    fn from(textarea: Textarea<'a, Message>) -> Self {
        Self::Textarea(textarea)
    }
}

/// Placement of an [`Addon`] within the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, std::default::Default)]
pub enum Align {
    /// Before the control, on its line.
    #[default]
    InlineStart,
    /// After the control, on its line.
    InlineEnd,
    /// Above the control, full width.
    BlockStart,
    /// Below the control, full width.
    BlockEnd,
}

/// Content beside or around the control (`InputGroupAddon`): muted
/// `text-sm font-medium`, icons at 16px.
pub struct Addon<W> {
    content: W,
    align: Align,
    divider: bool,
}

/// Create an [`Addon`] before the control.
pub fn addon<W>(content: W) -> Addon<W> {
    Addon {
        content,
        align: Align::InlineStart,
        divider: false,
    }
}

impl<W> Addon<W> {
    /// Draw a full-width divider between a block addon and the control.
    pub fn divider(mut self) -> Self {
        self.divider = true;
        self
    }

    /// Set where the addon sits.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
}

/// Muted `text-sm` text for an addon (`InputGroupText`).
pub fn text<'a>(content: impl iced_core::text::IntoFragment<'a>) -> Text<'a> {
    text::muted(content).line_height(Pixels(20.))
}

/// A compact ghost button for an addon (`InputGroupButton`, `size="xs"`).
/// Chain `.square()` for `size="icon-xs"`.
pub fn button<'a, Message: Clone + 'a>(
    content: impl Into<View<'a, Message>>,
) -> Button<'a, Message> {
    button::button(content).size(Size::Xs).style(button::Ghost)
}

/// A control and its addons in one bordered field.
pub struct InputGroup<'a, Message> {
    inherited: Inherited,
    control: Control<'a, Message>,
    addons: Vec<Addon<View<'a, Message>>>,
    disabled: bool,
    style: StyleFn<'a, Theme>,
}

/// Create an [`InputGroup`] around `control`, an Input or a Textarea.
pub fn input_group<'a, Message>(
    control: impl Into<Control<'a, Message>>,
) -> InputGroup<'a, Message> {
    InputGroup {
        inherited: Inherited::default(),
        control: control.into(),
        addons: Vec::new(),
        disabled: false,
        style: Default.into(),
    }
}

impl<'a, Message: 'a> InputGroup<'a, Message> {
    /// Add an addon; addons sharing an alignment keep their order.
    pub fn addon<W: Into<View<'a, Message>>>(mut self, addon: Addon<W>) -> Self {
        self.addons.push(Addon {
            content: addon.content.into(),
            align: addon.align,
            divider: addon.divider,
        });
        self
    }

    /// Disable the control and dim the group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set the surface style: `input::Invalid`, or any Input style.
    pub fn style(mut self, style: impl Into<StyleFn<'a, Theme>>) -> Self {
        self.style = style.into();
        self
    }
}

impl<'a, Message: Clone + 'a> Compose<Message> for InputGroup<'a, Message> {
    fn inherit(&mut self, from: &Inherited) {
        self.inherited = self.inherited.or(*from);
        self.disabled |= from.is_disabled();
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let InputGroup {
            inherited,
            control: field,
            addons,
            disabled,
            style,
        } = *self;

        let mut control_padding = Padding::from([4., 10.]);
        for addon in &addons {
            match addon.align {
                Align::InlineStart => control_padding.left = 6.,
                Align::InlineEnd => control_padding.right = 6.,
                Align::BlockStart => control_padding.bottom = 12.,
                Align::BlockEnd => control_padding.top = 12.,
            }
        }
        let is_textarea = matches!(field, Control::Textarea(_));
        let mut field: View<'a, Message> = match field {
            Control::Input(input) => input
                .group_padding(control_padding)
                .width(Fill)
                .style(Box::new(control) as StyleFn<'a, Theme>)
                .into(),
            Control::Textarea(area) => area
                .resizable(false)
                .style(Box::new(textarea) as text_editor::StyleFn<'a, Theme>)
                .into(),
        };
        field.inherit(&inherited.without_join().with_disabled(disabled));

        let (mut start, mut end, mut above, mut below) = (vec![], vec![], vec![], vec![]);

        for Addon {
            mut content,
            align,
            divider,
        } in addons
        {
            // `gap-2 py-1.5 text-sm font-medium text-muted-foreground`,
            // icons at `size-4`; dimmed with a disabled group.
            content.inherit(
                &inherited
                    .without_join()
                    .with_size(Size::Default)
                    .with_weight(Weight::Medium)
                    .with_disabled(disabled),
            );

            let padding = match align {
                Align::InlineStart => Padding::ZERO.left(8),
                Align::InlineEnd => Padding::ZERO.right(8),
                Align::BlockStart => Padding::ZERO
                    .top(8)
                    .bottom(if divider { 8 } else { 6 })
                    .left(10)
                    .right(10),
                Align::BlockEnd => Padding::ZERO
                    .bottom(8)
                    .top(if divider { 8 } else { 6 })
                    .left(10)
                    .right(10),
            };

            let addon = Container::new(content)
                .padding(padding)
                .align_y(Vertical::Center)
                .style(|theme: &Theme| -> theme::container::Style {
                    container::Style::default()
                        .color(theme.muted.foreground)
                        .into()
                });

            let addon = match align {
                Align::BlockStart | Align::BlockEnd => addon.width(Fill),
                _ => addon,
            };
            let addon: View<'a, Message> = match (align, divider) {
                (Align::BlockStart, true) => {
                    crate::column![addon, crate::rule::horizontal(1).boxed()]
                        .width(Fill)
                        .into()
                }
                (Align::BlockEnd, true) => {
                    crate::column![crate::rule::horizontal(1).boxed(), addon]
                        .width(Fill)
                        .into()
                }
                _ => addon.into(),
            };
            let addon = signal::marker(addon.compose(), widget::Focus, Press::Any)
                .boxed()
                .into();
            match align {
                Align::InlineStart => start.push(addon),
                Align::InlineEnd => end.push(addon),
                Align::BlockStart => above.push(addon),
                Align::BlockEnd => below.push(addon),
            }
        }

        let line: View<'a, Message> = if start.is_empty() && end.is_empty() {
            field
        } else {
            Row::with_children(start.into_iter().chain([field]).chain(end))
                .padding([0, 1])
                .align_y(if is_textarea {
                    Alignment::Start
                } else {
                    Alignment::Center
                })
                .width(Fill)
                .into()
        };

        let content: Element<'a, Message, Theme, Renderer> = if above.is_empty() && below.is_empty()
        {
            line.compose()
        } else {
            Column::with_children(above.into_iter().chain([line]).chain(below))
                .padding(1)
                .width(Fill)
                .align_x(Horizontal::Left)
                .into()
        };

        widget::Surface::new(content, style)
            .join(inherited.join())
            .disabled(disabled)
            .boxed()
    }
}

impl<'a, Message: Clone + 'a> From<InputGroup<'a, Message>> for View<'a, Message> {
    fn from(group: InputGroup<'a, Message>) -> Self {
        View::new(group)
    }
}

impl<'a, Message: Clone + 'a> From<InputGroup<'a, Message>>
    for Element<'a, Message, Theme, Renderer>
{
    fn from(group: InputGroup<'a, Message>) -> Self {
        Box::new(group).compose()
    }
}
