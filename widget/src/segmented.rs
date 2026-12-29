//! A single-choice picker with a shared sliding indicator.
//!
//! Keep item IDs stable when changing labels or reordering choices. The
//! selected ID comes from the caller. Activating it again sends the same
//! message, so an application can handle reselection without clearing it.
//!
//! ```ignore
//! use icedcn::widget::{Id, segmented};
//!
//! let picker = segmented(
//!     Id::new("week"),
//!     [
//!         segmented::item("day", "Day", "day"),
//!         segmented::item("week", "Week", "week"),
//!         segmented::item("month", "Month", "month").disabled(true),
//!     ],
//! );
//! ```
//!
//! In a view, pass your current ID and replace the example messages with
//! your own. The picker accepts text or a composed label, such as an icon
//! and text. Keep labels noninteractive so the picker owns keyboard focus.

mod indicator;

use crate::button::widget::{Button, Status, Style, StyleFn};
use crate::compose::{Compose, Inherited, View, from_compose};
use crate::signal::{self, Press};
use crate::tabs::{Orientation, list::List};
use iced_core::Length::{Fill, Shrink};
use iced_core::alignment::Vertical;
use iced_core::widget::{Id, Meta, Operation, Tree, tree};
use iced_core::{
    Border, Element, Event, Layout, Length, Point, Rectangle, Shell, Size, Vector, Widget, layout,
    mouse, overlay, renderer, touch,
};
use iced_widget::{Container, Renderer, Row};
use icedcn_core::{Theme, radius};
use std::collections::HashMap;
use std::slice;

/// Space between the track edge and its segments.
pub const INSET: f32 = 2.0;
/// Default horizontal padding on each side of a label.
pub const PADDING: f32 = 10.0;

/// Horizontal space on each side of a label, excluding the track's [`INSET`].
pub const fn padding(size: crate::Size) -> f32 {
    match size {
        crate::Size::Xs => 6.0,
        crate::Size::Sm => 8.0,
        _ => PADDING,
    }
}

/// An option identified independently of its label.
pub struct Item<'a, Message> {
    id: Id,
    label: View<'a, Message>,
    on_select: Message,
    disabled: bool,
}

/// Create a segment. Use a distinct ID for each choice.
pub fn item<'a, Message>(
    id: impl Into<Id>,
    label: impl Into<View<'a, Message>>,
    on_select: Message,
) -> Item<'a, Message> {
    Item {
        id: id.into(),
        label: label.into(),
        on_select,
        disabled: false,
    }
}

impl<Message> Item<'_, Message> {
    /// Exclude this segment from keyboard and pointer selection.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A controlled picker with a single Tab stop.
pub struct Segmented<'a, Message> {
    selected: Id,
    items: Vec<Item<'a, Message>>,
    width: Length,
    size: crate::Size,
    animate: bool,
}

/// Create a picker. Left, Right, Home and End select an enabled item.
pub fn segmented<'a, Message: 'a>(
    selected: Id,
    items: impl IntoIterator<Item = Item<'a, Message>>,
) -> Segmented<'a, Message> {
    Segmented {
        selected,
        items: items.into_iter().collect(),
        width: Shrink,
        size: crate::Size::Default,
        animate: true,
    }
}

impl<Message> Segmented<'_, Message> {
    /// With [`Shrink`], segments fit their labels and wrap onto new lines as
    /// needed. Pass [`Fill`] to divide the available width equally in one row.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Set the minimum track height, label padding and default typography.
    /// [`crate::Size::Xs`] fits a 24px track. Taller labels expand the row.
    pub fn size(mut self, size: impl Into<crate::Size>) -> Self {
        self.size = size.into();
        self
    }

    /// Slide the indicator between choices. Disable to switch instantly.
    pub fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }
}

from_compose!([] Segmented<'a, Message>);

#[derive(Clone)]
struct Select(usize);

impl<'a, Message: Clone + 'a> Compose<Message> for Segmented<'a, Message> {
    fn inherit(&mut self, from: &Inherited) {
        for item in &mut self.items {
            item.disabled |= from.is_disabled();
            item.label.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let mut ids = Vec::with_capacity(self.items.len());
        let mut messages = Vec::with_capacity(self.items.len());
        let mut buttons = Vec::with_capacity(self.items.len());
        let (label, vertical) = match self.size {
            crate::Size::Xs | crate::Size::Sm => (self.size, 2.0),
            crate::Size::Default => (crate::Size::Sm, 4.0),
            size => (size, 4.0),
        };
        let text = Inherited::default().with_text_size(label);
        let height = Shrink.min(self.size.height() - 2. * INSET);
        let padding = [vertical, padding(self.size)];
        let fill = self.width.is_fill();
        let width = if fill { Fill } else { Shrink };
        for (index, mut item) in self.items.into_iter().enumerate() {
            let selected = self.selected == item.id;
            let style: StyleFn<'a, Theme> =
                Box::new(move |theme, status| face(theme, status, selected));
            item.label.inherit(&text);
            let button = Button::new(item.label.compose())
                .id(item.id.clone())
                .disabled(item.disabled)
                .width(width)
                .height(height)
                .border_box(true)
                .translate(false)
                .animate_hover(false)
                .padding(padding)
                .interaction(mouse::Interaction::Pointer)
                .style(style);
            let marker = signal::marker(button, Select(index), Press::Captured);
            let marker = if item.disabled {
                marker
            } else {
                marker.control(selected)
            };
            // Keep every option addressable even when it isn't the tab stop.
            buttons.push(Container::new(marker).id(item.id.clone()).width(width));
            ids.push(item.id);
            messages.push(item.on_select);
        }
        let row = Row::from_vec(buttons)
            .padding(INSET)
            .width(self.width)
            .align_y(Vertical::Center);
        let content = Track {
            row: if fill {
                row._boxed()
            } else {
                row.wrap()._boxed()
            },
            selected: ids.iter().position(|id| id == &self.selected),
            ids,
            animate: self.animate,
        };
        let list = List {
            content,
            orientation: Some((Orientation::Horizontal, None)),
            single_tab_stop: true,
        };
        signal::owner(list, move |Select(index)| messages[index].clone()).into()
    }
}

fn face(theme: &Theme, status: Status, selected: bool) -> Style {
    let ink = match status {
        Status::Disabled => theme.muted.foreground.scale_alpha(0.55),
        Status::Active if !selected && !theme.neutral.is_dark && theme.controls.is_none() => {
            theme.muted.foreground.darken(0.07)
        }
        Status::Active if !selected => theme.muted.foreground,
        _ => theme.neutral.foreground,
    };
    Style {
        text_color: ink.into(),
        border: Border {
            color: theme.neutral.ring.into(),
            radius: theme.control_radius(radius::MD).into(),
            width: if matches!(status, Status::Focused { .. }) {
                1.5
            } else {
                0.0
            },
        },
        ..Style::default()
    }
}

struct Track<'a, Message> {
    row: Element<'a, Message, Theme, Renderer>,
    ids: Vec<Id>,
    selected: Option<usize>,
    animate: bool,
}

#[derive(Default)]
struct State {
    ids: Vec<Id>,
    indicator: indicator::Indicator,
}

impl<Message> Meta for Track<'_, Message> {}

impl<Message> Widget<Message, Theme, Renderer> for Track<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        // Reconcile by ID before the row diffs by position. Focus and an
        // in-flight press stay attached to their original segment.
        if state.ids != self.ids {
            if let Some(row) = tree.children.first_mut() {
                let mut saved: HashMap<_, _> =
                    state.ids.drain(..).zip(row.children.drain(..)).collect();
                row.children.extend(
                    self.ids
                        .iter()
                        .map(|id| saved.remove(id).unwrap_or_else(Tree::empty)),
                );
            }
            state.ids.clone_from(&self.ids);
        }
        tree.diff_children(slice::from_mut(&mut self.row));
    }

    fn size(&self) -> Size<Length> {
        self.row.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        let row = &mut tree.children[0];
        self.row.layout(row, renderer, limits);
        tree.size = row.size;
        let indicator = &mut tree.state.downcast_mut::<State>().indicator;
        if let Some(index) = self.selected {
            let item = &row.children[index];
            let bounds = Rectangle::new(Point::ORIGIN + item.translation, item.size);
            indicator.target(&self.ids[index], bounds, self.animate);
        } else {
            *indicator = indicator::Indicator::default();
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        tree.state
            .downcast_mut::<State>()
            .indicator
            .update(event, shell);
        let cursor = match event {
            Event::Touch(
                touch::Event::FingerPressed { position, .. }
                | touch::Event::FingerMoved { position, .. }
                | touch::Event::FingerLifted { position, .. },
            ) => mouse::Cursor::Available(*position),
            _ => cursor,
        };
        self.row.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let row = &tree.children[0];
        let bounds = layout.bounds();
        indicator::track(renderer, theme, bounds);
        for (i, pair) in row.children.windows(2).enumerate() {
            let left = &pair[0];
            if self.selected != Some(i)
                && self.selected != Some(i + 1)
                && left.translation.x < pair[1].translation.x
            {
                indicator::divider(
                    renderer,
                    theme,
                    Rectangle::new(bounds.position() + left.translation, left.size),
                );
            }
        }
        tree.state
            .downcast_ref::<State>()
            .indicator
            .draw(renderer, theme, bounds.position());
        self.row
            .draw(row, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.row
            .operate(&mut tree.children[0], layout, viewport, renderer, operation);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.row
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, Renderer>> {
        self.row.overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}
