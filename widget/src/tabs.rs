//! Tabs for switching between panels. The content closure receives a [`Handle`] for arranging
//! the tab list, triggers, and panels.
//!
//! ```ignore
//! use icedcn::widget::{column, tabs};
//!
//! tabs(|t| {
//!     column![
//!         t.list([
//!             t.trigger("overview", "Overview"),
//!             t.trigger("analytics", "Analytics"),
//!         ]),
//!         t.content("overview", overview()),
//!         t.content("analytics", analytics()),
//!     ]
//!     .spacing(8)
//! })
//! .default_value("overview")
//! // Controlled: .value(&self.tab).on_value_change(Message::TabChanged)
//! ```
//!
//! Only the active panel is mounted. Switching tabs resets state kept in the outgoing panel’s
//! widget tree.

pub(crate) mod list;

use crate::column::Column;
use iced_core::Length::Fill;
use iced_core::alignment::Vertical;
use iced_core::widget::Id;
use iced_core::{Element, Length};
use iced_widget::component::{self, Component};
use iced_widget::{self, Space};
use iced_widget::{Renderer, Widget};
use icedcn_core::Theme;
use icedcn_core::theme::{container, tabs};

use crate::Size;
use crate::button::button;
use crate::compose::{Compose, Inherited, View};
use crate::container::Container;
use crate::row::Row;
use crate::scrollable::Visibility;
use crate::signal::{self, Press};

/// A set of panels, one shown at a time, chosen by its triggers.
pub struct Tabs<'a, Message> {
    body: Body<'a, Message>,
    value: Option<String>,
    default_value: String,
    on_value_change: Option<Box<dyn Fn(String) -> Message + 'a>>,
    width: Length,
    orientation: Orientation,
    line: bool,
    baseline: bool,
    list_width: Length,
    rounded: bool,
    inherited: Inherited,
}

/// The closure that builds a [`Tabs`]'s content.
type Body<'a, Message> = Box<dyn Fn(&Handle) -> View<'a, Message> + 'a>;

/// What a [`Tabs`]'s content closure receives: the selected value, and the
/// builders for the list, its triggers and the panels.
#[derive(Debug, Clone)]
pub struct Handle {
    scroll: Id,
    value: String,
    list_width: Length,
    rounded: bool,
    orientation: Orientation,
    line: bool,
    baseline: bool,
}

/// List layout and arrow-key direction.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

/// The signal a trigger records when pressed: the value it selects.
#[derive(Debug, Clone)]
struct Select(String);

/// The tabs' private events.
#[derive(Debug, Clone)]
pub enum Event<Message> {
    /// A trigger selected a value.
    Select(String),
    /// The content published an app message.
    App(Message),
}

/// The selected value of uncontrolled tabs.
#[derive(Debug)]
pub struct State {
    value: Option<String>,
    scroll: Id,
}
impl Default for State {
    fn default() -> Self {
        Self {
            value: None,
            scroll: Id::unique(),
        }
    }
}

/// Create uncontrolled [`Tabs`] whose content is built by `body`.
pub fn tabs<'a, Message, W: Into<View<'a, Message>>>(
    body: impl Fn(&Handle) -> W + 'a,
) -> Tabs<'a, Message> {
    Tabs {
        body: Box::new(move |handle| body(handle).into()),
        value: None,
        default_value: String::new(),
        on_value_change: None,
        width: Length::Shrink,
        list_width: Length::Shrink,
        rounded: false,
        orientation: Orientation::Horizontal,
        line: false,
        baseline: false,
        inherited: Inherited::default(),
    }
}

impl<'a, Message> Tabs<'a, Message> {
    /// Control the tabs: `value` is always the selected one, and a trigger
    /// only publishes [`on_value_change`](Self::on_value_change).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The value uncontrolled tabs start on.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Set the message published with the new value when a trigger selects
    /// another tab.
    pub fn on_value_change(mut self, on_change: impl Fn(String) -> Message + 'a) -> Self {
        self.on_value_change = Some(Box::new(on_change));
        self
    }

    /// Orient the list vertically or horizontally.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Display the active tab with a line indicator instead of a filled pill.
    pub fn line(mut self, line: bool) -> Self {
        self.line = line;
        self
    }

    /// Draw a one-pixel divider behind the active underline across a
    /// horizontal tab list. Only applies with [`line(true)`](Self::line).
    pub fn baseline(mut self, baseline: bool) -> Self {
        self.baseline = baseline;
        self
    }

    /// Set the width of the tabs.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Set the tab strip width. Horizontal triggers share any extra width equally.
    pub fn list_width(mut self, width: impl Into<Length>) -> Self {
        self.list_width = width.into();
        self
    }

    /// Round the list and its triggers into pills.
    pub fn rounded(mut self) -> Self {
        self.rounded = true;
        self
    }

    fn selected<'s>(&'s self, state: &'s State) -> &'s str {
        self.value
            .as_deref()
            .or(state.value.as_deref())
            .unwrap_or(&self.default_value)
    }
}

impl Handle {
    /// The selected value.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// The `TabsList`: the muted pill holding the triggers.
    pub fn list<'a, Message: 'a, T: Into<View<'a, Message>>>(
        &self,
        triggers: impl IntoIterator<Item = T>,
    ) -> View<'a, Message> {
        let gap = if self.line { 4 } else { 0 };
        let children = triggers.into_iter().map(Into::into);
        let content: View<'a, Message> = match self.orientation {
            Orientation::Horizontal => Row::with_children(children)
                .spacing(gap)
                .width(self.list_width)
                .into(),
            Orientation::Vertical => Column::with_children(children)
                .spacing(gap)
                .width(self.list_width)
                .stretch()
                .into(),
        };
        let mut content = Container::new(content).width(self.list_width).padding(3);
        if self.orientation == Orientation::Horizontal {
            if self.line {
                content = content.padding([0, 3]);
            }
            content = content.center_y(32);
        }
        if !self.line {
            let rounded = self.rounded;
            content = content.style(move |theme: &Theme| {
                let mut style = tabs::list(theme);
                if rounded {
                    style.border.radius = 18.0.into();
                }
                style
            });
        }
        let horizontal =
            self.orientation == Orientation::Horizontal && self.list_width == Length::Shrink;
        let baseline = self.line && self.baseline && self.orientation == Orientation::Horizontal;
        let content = if horizontal {
            crate::scrollable(content)
                .horizontal()
                .id(self.scroll.clone())
                .visibility(if baseline {
                    Visibility::Scroll
                } else {
                    Visibility::Always
                })
                .into()
        } else {
            View::from(content)
        };
        let content = if baseline {
            let rule = Container::new(crate::separator())
                .width(Fill)
                .height(Fill)
                .align_y(Vertical::Bottom);
            crate::stack([content]).push_under(rule.into()).into()
        } else {
            content
        };
        View::from(
            list::List {
                content: content.compose(),
                orientation: Some((self.orientation, horizontal.then(|| self.scroll.clone()))),
                single_tab_stop: true,
            }
            .boxed(),
        )
    }

    /// A trigger that selects `value` and can be individually disabled.
    pub fn trigger<'a, Message, W>(
        &self,
        value: impl Into<String>,
        label: W,
    ) -> Trigger<'a, Message, W> {
        let value = value.into();
        let active = value == self.value;
        let line = self.line;
        let rounded = self.rounded;
        let style: iced_widget::button::StyleFn<'a, Theme> = Box::new(move |theme, status| {
            let mut style = tabs::trigger(theme, status, active);
            if rounded {
                style.shadow = Default::default();
                style.border.color = icedcn_core::Color::TRANSPARENT;
            }
            if line {
                style.background = None;
                style.border.width = 0.0;
                style.shadow = Default::default();
            }
            style.into()
        });
        let mut button = button(label)
            .size(Size::Xs)
            .text_size(Size::Default)
            .height(if self.orientation == Orientation::Vertical {
                26
            } else {
                25
            })
            .padding([2, 7])
            .translate(false)
            .focus_ring(3, |theme| theme.neutral.ring.alpha(0.5))
            .style(style);
        if self.list_width != Length::Shrink {
            button = button.width(Fill);
        }
        if self.rounded {
            button = button.height(25).padding([2, 6]).rounded();
        }
        Trigger {
            button,
            id: None,
            value,
            disabled: false,
            active,
            line,
            orientation: self.orientation,
        }
    }

    /// A `TabsContent` panel, shown only while `value` is selected.
    pub fn content<'a, Message: 'a>(
        &self,
        value: &str,
        child: impl Into<View<'a, Message>>,
    ) -> View<'a, Message> {
        if value == self.value {
            child.into()
        } else {
            View::from(iced_widget::Space::new())
        }
    }
}

/// A trigger button that records [`Select`] when pressed.
pub struct Trigger<'a, Message, W> {
    button: crate::Button<'a, Message, W>,
    id: Option<Id>,
    value: String,
    disabled: bool,
    active: bool,
    line: bool,
    orientation: Orientation,
}

impl<Message, W> Trigger<'_, Message, W> {
    /// Identify the trigger button for focus operations and interaction tests.
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Exclude this trigger from pointer and keyboard selection.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<'a, Message, W> Trigger<'a, Message, W> {
    /// Show an inset keyboard focus border instead of the default outer ring.
    pub fn focus_border(
        mut self,
        width: impl Into<iced_core::Pixels>,
        color: fn(&Theme) -> icedcn_core::Color,
    ) -> Self {
        self.button = self.button.focus_border(width, color);
        self
    }
}

impl<'a, Message: Clone + 'a, W: Into<View<'a, Message>> + 'a> From<Trigger<'a, Message, W>>
    for View<'a, Message>
{
    fn from(trigger: Trigger<'a, Message, W>) -> Self {
        View::new(trigger)
    }
}

impl<'a, Message: Clone + 'a, W: Into<View<'a, Message>> + 'a> Compose<Message>
    for Trigger<'a, Message, W>
{
    fn inherit(&mut self, from: &Inherited) {
        self.disabled |= from.is_disabled();
        Compose::inherit(&mut self.button, from);
    }
    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Trigger {
            button,
            id,
            value,
            disabled,
            active,
            line,
            orientation,
        } = *self;
        let button = button.disabled(disabled);
        // Roving focus exposes only one tab stop. Keep every trigger
        // addressable by its bounds, including inactive tabs.
        let button: View<'a, Message> = match id {
            Some(id) => Container::new(button.id(id.clone()))
                .id(id)
                .width(Length::Fit)
                .into(),
            None => button.into(),
        };
        let content: View<'a, Message> = if line {
            let indicator =
                Container::new(Space::new()).style(move |theme: &Theme| container::Style {
                    background: active.then(|| theme.neutral.foreground.into()),
                    ..container::Style::default()
                });
            match orientation {
                Orientation::Horizontal => crate::column![button, indicator.width(Fill).height(2)]
                    .padding([3, 0, 0, 0])
                    .spacing(2)
                    .into(),
                Orientation::Vertical => crate::row![button, indicator.width(2).height(Fill)]
                    .spacing(2)
                    .into(),
            }
        } else {
            button
        };
        let marker = signal::marker(content.compose(), Select(value), Press::Captured);
        if disabled {
            marker.into()
        } else {
            marker.control(active).into()
        }
    }
}

impl<'a, Message: 'static> Component<'a, Message, Theme, Renderer> for Tabs<'a, Message> {
    type State = State;
    type Event = Event<Message>;

    fn diff(&mut self, state: &mut State) {
        if self.value.is_none() && state.value.is_none() {
            state.value = Some(self.default_value.clone());
        }
    }

    fn update(
        &self,
        state: &mut State,
        event: Event<Message>,
        _renderer: &Renderer,
    ) -> Option<Message> {
        match event {
            Event::App(message) => Some(message),
            Event::Select(value) => {
                if value == self.selected(state) {
                    return None;
                }

                if self.value.is_none() {
                    state.value = Some(value.clone());
                }

                self.on_value_change
                    .as_ref()
                    .map(|on_change| on_change(value))
            }
        }
    }

    fn view(&self, state: &State) -> impl Widget<Event<Message>, Theme, Renderer> + 'a {
        let handle = Handle {
            scroll: state.scroll.clone(),
            value: self.selected(state).to_owned(),
            list_width: self.list_width,
            rounded: self.rounded,
            orientation: self.orientation,
            line: self.line,
            baseline: self.baseline,
        };

        let mut body = (self.body)(&handle);
        body.inherit(&self.inherited);

        let body = iced_widget::container(body.compose().map(Event::App)).width(self.width);

        signal::owner(body, |Select(value)| Event::Select(value))
    }
}

impl<'a, Message: 'static> Compose<Message> for Tabs<'a, Message> {
    fn inherit(&mut self, from: &Inherited) {
        self.inherited = self.inherited.or(*from);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        component::component(*self).boxed()
    }
}

impl<'a, Message: 'static> From<Tabs<'a, Message>> for View<'a, Message> {
    fn from(tabs: Tabs<'a, Message>) -> Self {
        View::new(tabs)
    }
}

impl<'a, Message: 'static> From<Tabs<'a, Message>> for Element<'a, Message, Theme, Renderer> {
    fn from(tabs: Tabs<'a, Message>) -> Self {
        component::component(tabs).boxed()
    }
}
