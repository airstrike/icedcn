//! A choice field built on iced’s `pick_list`. With no explicit selection, the field displays
//! the first item. A leading item with an empty value can serve as a prompt.
//!
//! ```ignore
//! use icedcn::widget::native_select;
//!
//! native_select([
//!     native_select::item("", "Select status"),
//!     native_select::item("todo", "Todo"),
//!     native_select::item("done", "Done"),
//! ])
//! // Controlled: .value(&self.status).on_value_change(Message::Status)
//! ```
//!
//! # Variants
//!
//! Use `.style(native_select::Invalid)` to indicate a validation error.

use crate::button::widget;
use std::borrow::Cow;
use std::fmt;
use std::rc::Rc;

use iced_core::{Element, Length, Padding};
use iced_widget::component::{self, Component};
use iced_widget::pick_list::{Status, Style, StyleFn};
use iced_widget::{Renderer, Widget};
use icedcn_core::Theme;

use crate::compose::{Compose, Inherited, View};
use crate::select::Position;
use crate::{Size, select};

pub use icedcn_core::theme::native_select::{Default, Invalid};

/// One choice of a [`NativeSelect`] (`NativeSelectOption`), borrowing its
/// text where the caller can lend it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item<'a> {
    /// A selectable option, identified by its value.
    Option {
        value: Cow<'a, str>,
        label: Cow<'a, str>,
    },
    /// A labeled group whose heading cannot be selected.
    Group {
        label: Cow<'a, str>,
        options: Vec<Item<'a>>,
    },
}

/// Create a selectable option.
pub fn item<'a>(value: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>) -> Item<'a> {
    Item::Option {
        value: value.into(),
        label: label.into(),
    }
}

/// Group related options under a noninteractive heading.
pub fn group<'a>(
    label: impl Into<Cow<'a, str>>,
    options: impl IntoIterator<Item = Item<'a>>,
) -> Item<'a> {
    Item::Group {
        label: label.into(),
        options: options.into_iter().collect(),
    }
}

impl<'a> Item<'a> {
    fn entries(&self) -> select::Entry<'a> {
        match self {
            Self::Option { value, label } => select::item(value.clone(), label.clone()),
            Self::Group { label, options } => select::group(
                std::iter::once(select::label(label.clone()))
                    .chain(options.iter().map(Item::entries)),
            ),
        }
    }
    fn options(&self) -> Box<dyn Iterator<Item = &Self> + '_> {
        match self {
            Self::Option { .. } => Box::new(std::iter::once(self)),
            Self::Group { options, .. } => Box::new(options.iter().flat_map(Item::options)),
        }
    }
    fn value(&self) -> Option<&str> {
        match self {
            Self::Option { value, .. } => Some(value),
            Self::Group { .. } => None,
        }
    }
}
impl fmt::Display for Item<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Option { label, .. } | Self::Group { label, .. } => f.write_str(label),
        }
    }
}

/// A shared style, cloned into every view the component builds.
type Paint<'a> = Rc<dyn Fn(&Theme, Status) -> Style + 'a>;

/// A field that picks one of a list of options.
pub struct NativeSelect<'a, Message> {
    items: Vec<Item<'a>>,
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<Box<dyn Fn(String) -> Message + 'a>>,
    disabled: bool,
    size: Size,
    width: Length,
    style: Paint<'a>,
}

/// The chosen value of an uncontrolled select.
#[derive(Debug, std::default::Default)]
pub struct State {
    value: Option<String>,
}

/// Create an uncontrolled [`NativeSelect`] over `items`, showing the first.
pub fn native_select<'a, Message>(
    items: impl IntoIterator<Item = Item<'a>>,
) -> NativeSelect<'a, Message> {
    let style: StyleFn<'a, Theme> = Default.into();

    NativeSelect {
        items: items.into_iter().collect(),
        value: None,
        default_value: None,
        on_value_change: None,
        disabled: false,
        size: Size::Default,
        width: Length::Shrink,
        style: Rc::from(style),
    }
}

impl<'a, Message> NativeSelect<'a, Message> {
    /// Control the select: it always shows `value`, and choosing another
    /// option only publishes [`on_value_change`](Self::on_value_change).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The value an uncontrolled select starts on (the first option's by
    /// default).
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Set the message published with the newly chosen value.
    pub fn on_value_change(mut self, on_change: impl Fn(String) -> Message + 'a) -> Self {
        self.on_value_change = Some(Box::new(on_change));
        self
    }

    /// Disable the select.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Set the size: `Sm` (28px) or `Default` (32px).
    pub fn size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }

    /// Set the control width, fitting its options by default.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Set the style: `native_select::Invalid`, or any pick list style.
    pub fn style(mut self, style: impl Into<StyleFn<'a, Theme>>) -> Self {
        self.style = Rc::from(style.into());
        self
    }

    fn selected<'s>(&'s self, state: &'s State) -> Option<&'s Item<'a>> {
        let value = self
            .value
            .as_deref()
            .or(state.value.as_deref())
            .or(self.default_value.as_deref());

        value
            .and_then(|value| {
                self.items
                    .iter()
                    .flat_map(Item::options)
                    .find(|item| item.value() == Some(value))
            })
            .or_else(|| self.items.iter().flat_map(Item::options).next())
    }
}

impl<'a, Message: 'static> Component<'a, Message, Theme, Renderer> for NativeSelect<'a, Message> {
    type State = State;
    type Event = String;

    fn update(&self, state: &mut State, value: String, _renderer: &Renderer) -> Option<Message> {
        if self.selected(state).and_then(Item::value) == Some(value.as_str()) {
            return None;
        }

        if self.value.is_none() {
            state.value = Some(value.clone());
        }

        self.on_value_change
            .as_ref()
            .map(|on_change| on_change(value))
    }

    fn view(&self, state: &State) -> impl Widget<String, Theme, Renderer> + 'a {
        // The stock pick list has no group-row model. A grouped Select keeps
        // headings outside the selection order and preserves submitted values.
        if self
            .items
            .iter()
            .any(|item| matches!(item, Item::Group { .. }))
        {
            let paint = Rc::clone(&self.style);
            let mut list = select(self.items.iter().map(Item::entries))
                .trigger_style(move |theme, button, open, selected| {
                    let hovered = matches!(
                        button,
                        widget::Status::Hovered | widget::Status::Focused { is_hovered: true }
                    );
                    let status = if button == widget::Status::Disabled {
                        Status::Disabled
                    } else if open {
                        Status::Opened {
                            is_hovered: hovered,
                        }
                    } else if hovered {
                        Status::Hovered
                    } else {
                        Status::Active
                    };
                    let paint = paint(theme, status);
                    widget::Style {
                        background: Some(paint.background),
                        border: paint.border,
                        text_color: if selected {
                            paint.text_color
                        } else {
                            paint.placeholder_color
                        },
                        ..widget::Style::default()
                    }
                })
                .position(Position::Popper)
                .width(self.width)
                .size(self.size)
                .disabled(self.disabled);
            if let Some(current) = self.selected(state).and_then(Item::value) {
                list = list.value(current);
            }
            return Element::from(list.on_value_change(|value| value));
        }
        let selected = self.selected(state).cloned();
        let height = self.size.height();
        // `py-1 pl-2.5` around a `text-sm` line, centered in the
        // bordered field's height.
        let vertical = ((height - 2.0 - 18.0) / 2.0).max(0.0);
        let style = Rc::clone(&self.style);

        let pick_list = iced_widget::pick_list(selected, self.items.clone(), Item::to_string)
            .width(self.width)
            .text_size(self.size.text_size())
            .padding(Padding {
                top: vertical,
                bottom: vertical,
                left: 10.0,
                right: 10.0,
            })
            .style(move |theme: &Theme, status| style(theme, status));

        if self.disabled {
            pick_list.boxed()
        } else {
            pick_list
                .on_select(|item| item.value().unwrap_or_default().to_owned())
                .boxed()
        }
    }
}

impl<'a, Message: 'static> Compose<Message> for NativeSelect<'a, Message> {
    fn inherit(&mut self, from: &Inherited) {
        self.disabled |= from.is_disabled();
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        component::component(*self).boxed()
    }
}

impl<'a, Message: 'static> From<NativeSelect<'a, Message>> for View<'a, Message> {
    fn from(select: NativeSelect<'a, Message>) -> Self {
        View::new(select)
    }
}

impl<'a, Message: 'static> From<NativeSelect<'a, Message>>
    for Element<'a, Message, Theme, Renderer>
{
    fn from(select: NativeSelect<'a, Message>) -> Self {
        component::component(select).boxed()
    }
}

#[cfg(test)]
mod tests {
    use iced_core::Length::Fill;
    use iced_core::renderer::Headless;
    use iced_core::widget::Tree;
    use iced_core::{Element, Size, Widget as _, layout};
    use iced_test::futures::futures::executor::block_on;
    use iced_widget::Renderer;
    use icedcn_core::Theme;

    use super::{group, item, native_select};

    #[test]
    fn explicit_width_reaches_flat_and_grouped_controls() {
        let renderer =
            block_on(Renderer::new(Default::default(), None)).expect("headless renderer");
        for grouped in [false, true] {
            for (width, expected) in [(Fill, 400.), (192.into(), 192.)] {
                let items = vec![item("one", "One"), item("two", "Two")];
                let items = if grouped {
                    vec![group("Choices", items)]
                } else {
                    items
                };
                let mut element: Element<'_, (), Theme, Renderer> =
                    native_select(items).width(width).into();
                let mut tree = Tree::new(&element);
                tree.diff(&mut element);
                element.layout(
                    &mut tree,
                    &renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(400., 200.)),
                );
                assert_eq!(tree.size.width, expected, "grouped: {grouped}");
            }
        }
    }
}
