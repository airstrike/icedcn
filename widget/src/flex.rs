//! Shared storage, composition and widget traversal for rows and columns.

use crate::compose::{Compose, Inherited, View};
use crate::{Column, Row};
use iced_core::alignment::Horizontal;
use iced_core::layout::{self, Layout, flex};
use iced_core::widget::{Meta, Operation, Tree, tree};
use iced_core::{
    Alignment, Element, Event, Length, Padding, Pixels, Rectangle, Shell, Size, Vector, Widget,
    mouse, overlay, renderer,
};
use iced_widget::Renderer;
use icedcn_core::Theme;

pub(crate) struct Settings {
    spacing: Option<f32>,
    width: Length,
    height: Length,
    padding: Padding,
    pub(crate) align: Alignment,
    pub(crate) max_width: f32,
    pub(crate) row_breakpoint: Option<f32>,
    pub(crate) reverse: bool,
    pub(crate) stretch: bool,
    pub(crate) wrap: bool,
    pub(crate) align_x: Horizontal,
}

impl Settings {
    fn new(align: Alignment) -> Self {
        Self {
            spacing: None,
            width: Length::Shrink,
            height: Length::Shrink,
            padding: Padding::ZERO,
            align,
            max_width: f32::INFINITY,
            row_breakpoint: None,
            reverse: false,
            stretch: false,
            wrap: false,
            align_x: Horizontal::Left,
        }
    }

    fn wrapping<W>(&self, children: Vec<W>) -> iced_widget::row::Wrapping<W> {
        iced_widget::Row::from_vec(children)
            .spacing(self.spacing.unwrap_or_default())
            .padding(self.padding)
            .width(self.width)
            .height(self.height)
            .align_y(self.align)
            .wrap()
            .align_x(self.align_x)
    }

    fn layout<Message, Theme, Renderer>(
        &self,
        children: &mut [impl Widget<Message, Theme, Renderer>],
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
        horizontal: bool,
    ) {
        if self.wrap {
            // A native row owns its children throughout the widget lifecycle.
            // Borrow them only for iced's wrapping pass.
            self.wrapping(children.iter_mut().collect())
                .layout(tree, renderer, limits);
            return;
        }

        let mut limits = *limits;

        if self.max_width.is_finite() {
            limits.max.width = if limits.infinite.width {
                self.max_width
            } else {
                limits.max.width.min(self.max_width)
            }
            .max(limits.min.width);
            limits.infinite.width = false;
        }

        let cache = tree.state.downcast_mut::<flex::Cache>();

        let axis = if horizontal
            || self
                .row_breakpoint
                .is_some_and(|width| limits.max.width >= width)
        {
            flex::Axis::Horizontal
        } else {
            flex::Axis::Vertical
        };
        let vertical = matches!(axis, flex::Axis::Vertical);
        let reverse = self.reverse && vertical;
        tree.size = flex::resolve(
            axis,
            renderer,
            &limits,
            self.width,
            self.height,
            self.padding,
            self.spacing.unwrap_or_default(),
            self.align,
            &mut tree.children,
            children,
            cache,
        );
        if self.stretch && vertical {
            let width = tree.size.width - self.padding.left - self.padding.right;
            for (child, state) in children.iter_mut().zip(&mut tree.children) {
                let size = Size::new(width, state.size.height);
                child.layout(state, renderer, &layout::Limits::new(size, size));
            }
        }
        if reverse {
            for child in &mut tree.children {
                child.translation.y = tree.size.height
                    - self.padding.bottom
                    - (child.translation.y - self.padding.top)
                    - child.size.height;
            }
        }
    }
}

macro_rules! builder {
    ($name:ident, $align:expr, $row:literal) => {
        impl<W> $name<W> {
            /// Creates an empty layout.
            pub fn new() -> Self {
                Self::from_vec(Vec::new())
            }

            /// Creates a layout from the given children.
            pub fn with_children(children: impl IntoIterator<Item = W>) -> Self {
                Self::from_vec(children.into_iter().collect())
            }

            /// Reuses an existing vector of children.
            pub fn from_vec(children: Vec<W>) -> Self {
                Self {
                    children,
                    settings: Settings::new($align),
                }
            }

            /// Appends one child.
            pub fn push(mut self, child: W) -> Self {
                self.children.push(child);
                self
            }

            /// Appends a collection of children.
            pub fn extend(mut self, children: impl IntoIterator<Item = W>) -> Self {
                self.children.extend(children);
                self
            }

            /// Sets the gap between adjacent children.
            pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
                self.settings.spacing = Some(spacing.into().0);
                self
            }

            /// Sets the width.
            pub fn width(mut self, width: impl Into<Length>) -> Self {
                self.settings.width = width.into();
                self
            }

            /// Sets the height.
            pub fn height(mut self, height: impl Into<Length>) -> Self {
                self.settings.height = height.into();
                self
            }

            /// Sets the padding around the children.
            pub fn padding(mut self, padding: impl Into<icedcn_core::Padding>) -> Self {
                self.settings.padding = padding.into().into();
                self
            }

            fn map_children<C>(self, f: impl FnMut(W) -> C) -> $name<C> {
                $name {
                    children: self.children.into_iter().map(f).collect(),
                    settings: self.settings,
                }
            }
        }

        impl<'a, Message: 'a> $name<Element<'a, Message, Theme, Renderer>> {
            fn into_element(mut self) -> Element<'a, Message, Theme, Renderer> {
                if self.settings.wrap {
                    // Composed rows can hand their vector to iced once, before layout.
                    self.children.retain(|child| !child.is_void());
                    self.settings.wrapping(self.children)._boxed()
                } else {
                    self._boxed()
                }
            }
        }

        impl<W> Default for $name<W> {
            fn default() -> Self {
                Self::new()
            }
        }

        impl<W> FromIterator<W> for $name<W> {
            fn from_iter<T: IntoIterator<Item = W>>(children: T) -> Self {
                Self::with_children(children)
            }
        }

        impl<'a, Message: 'a, W> From<$name<W>> for View<'a, Message>
        where
            W: Into<View<'a, Message>>,
        {
            fn from(widget: $name<W>) -> Self {
                View::new(widget.map_children(Into::into))
            }
        }

        impl<'a, Message: 'a, W> From<$name<W>> for Element<'a, Message, Theme, Renderer>
        where
            W: Into<View<'a, Message>>,
        {
            fn from(widget: $name<W>) -> Self {
                widget
                    .map_children(|child| child.into().compose())
                    .into_element()
            }
        }

        impl<Message, W: Compose<Message>> Compose<Message> for $name<W> {
            fn has_card_footer(&self) -> bool {
                self.children.iter().any(Compose::has_card_footer)
            }

            fn inherit(&mut self, from: &Inherited) {
                if !$row {
                    self.settings.spacing = self.settings.spacing.or(from.card_gap());
                }
                let from = from.without_card_gap();
                for child in &mut self.children {
                    child.inherit(&from);
                }
            }

            fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
            where
                Self: 'b,
                Message: 'b,
            {
                self.map_children(|child| Box::new(child).compose())
                    .into_element()
            }
        }
    };
}

macro_rules! widget {
    ($name:ident, $row:literal) => {
        impl<W> Meta for $name<W> {}

        impl<W, Message, Theme, Renderer> Widget<Message, Theme, Renderer> for $name<W>
        where
            W: Widget<Message, Theme, Renderer>,
        {
            fn tag(&self) -> tree::Tag {
                tree::Tag::of::<flex::Cache>()
            }

            fn state(&self) -> tree::State {
                tree::State::new(flex::Cache::default())
            }

            fn diff(&mut self, tree: &mut Tree) {
                self.children.retain(|child| !child.is_void());
                tree.diff_children(&mut self.children);

                // Match iced's Row when the caller explicitly requests Fit.
                let settings = &mut self.settings;
                if $row && (settings.width.is_fit() || settings.height.is_fit()) {
                    for child in &self.children {
                        let size = child.size();
                        settings.width = settings.width.stack(size.width);
                        settings.height = settings.height.cross(size.height);
                    }
                }
            }

            fn size(&self) -> Size<Length> {
                Size {
                    width: self.settings.width,
                    height: self.settings.height,
                }
            }

            fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
                self.settings
                    .layout(&mut self.children, tree, renderer, limits, $row);
            }

            fn operate(
                &mut self,
                tree: &mut Tree,
                layout: Layout,
                viewport: &Rectangle,
                renderer: &Renderer,
                operation: &mut dyn Operation,
            ) {
                if $row {
                    operation.container(None, layout.bounds(), viewport);
                }
                operation.traverse(&mut |operation| {
                    self.children
                        .iter_mut()
                        .zip(layout.iter_mut(&mut tree.children))
                        .for_each(|(child, (layout, state))| {
                            child.operate(state, layout, viewport, renderer, operation);
                        });
                });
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
                for (child, (layout, state)) in self
                    .children
                    .iter_mut()
                    .zip(layout.iter_mut(&mut tree.children))
                {
                    child.update(state, event, layout, cursor, renderer, shell, viewport);
                }
            }

            fn mouse_interaction(
                &self,
                tree: &Tree,
                layout: Layout,
                cursor: mouse::Cursor,
                viewport: &Rectangle,
                renderer: &Renderer,
            ) -> mouse::Interaction {
                self.children
                    .iter()
                    .zip(layout.iter(&tree.children))
                    .map(|(child, (layout, state))| {
                        child.mouse_interaction(state, layout, cursor, viewport, renderer)
                    })
                    .max()
                    .unwrap_or_default()
            }

            fn draw(
                &self,
                tree: &Tree,
                renderer: &mut Renderer,
                theme: &Theme,
                defaults: &renderer::Style,
                layout: Layout,
                cursor: mouse::Cursor,
                viewport: &Rectangle,
            ) {
                if let Some(clipped_viewport) = layout.bounds().intersection(viewport) {
                    let visible = if $row { viewport } else { &clipped_viewport };
                    for (child, (layout, state)) in self
                        .children
                        .iter()
                        .zip(layout.iter(&tree.children))
                        .filter(|(_, (layout, _))| layout.bounds().intersects(visible))
                    {
                        child.draw(state, renderer, theme, defaults, layout, cursor, viewport);
                    }
                }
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
                overlay::from_children(
                    &mut self.children,
                    tree,
                    layout,
                    renderer,
                    viewport,
                    translation,
                    window,
                )
            }
        }
    };
}

builder!(Row, Alignment::Center, true);
builder!(Column, Alignment::Start, false);
widget!(Row, true);
widget!(Column, false);

// Typed construction and the mixed-child macros exercise different paths.
#[cfg(test)]
mod tests {
    use crate::{Column, Inherited, Row, View, button, column, row, text};
    use iced_core::Length::{Fill, Fit};
    use iced_core::layout::Limits;
    use iced_core::widget::Tree;
    use iced_core::{Element, Point, Size, Widget};
    use iced_test::Simulator;
    use iced_test::simulator::click;
    use iced_widget::Space;
    use icedcn_core::Theme;

    #[test]
    fn native_children_keep_their_types_and_publish_messages() {
        let labels = [String::from("first"), String::from("second")];
        let buttons = labels.iter().map(|label| {
            iced_widget::button(Space::new().width(40).height(32))
                .padding(0)
                .on_press(label.as_str())
        });
        let items = column([row(buttons).spacing(4)]);
        let mut ui: Simulator<'_, &str, Theme, ()> = Simulator::new(items);
        ui.point_at(Point::new(50., 10.));
        ui.simulate(click());
        assert!(ui.drain().eq(["second"]));
    }

    #[test]
    fn fitted_rows_propagate_child_constraints() {
        let child = Space::new().width(Fill).height(Fill);
        let mut widget: Element<'_, (), Theme, ()> = row([child]).width(Fit).height(Fit)._boxed();
        let mut tree = Tree::new(&widget);
        tree.diff(&mut widget);
        assert_eq!(widget.size(), Size::new(Fill, Fill));
    }

    #[test]
    fn wrapped_rows_and_columns_keep_their_dimensions() {
        let cell = || Space::new().width(30).height(10);
        let cells: Row<Space> = row([cell()]).push(cell()).extend([cell()]);
        let rows: Column<Row<Space>> = [cells.spacing(4).wrap(), row([cell()])]
            .into_iter()
            .collect();
        let mut widget: Element<'_, (), Theme, ()> = rows.spacing(6)._boxed();
        let mut tree = Tree::new(&widget);
        tree.diff(&mut widget);
        widget.layout(
            &mut tree,
            &(),
            &Limits::new(Size::ZERO, Size::new(70., 100.)),
        );
        assert_eq!(tree.size, Size::new(64., 40.));
        assert_eq!(tree.children[0].children[2].translation.y, 14.);
        assert_eq!(tree.children[1].translation.y, 30.);
    }

    #[test]
    fn mixed_and_typed_children_inherit_disabled_state() {
        for disabled in [false, true] {
            let control = button(Space::new().width(40).height(32)).on_press(7);
            let controls = row([control]);
            let mut view: View<'_, u8> = column![controls, "Actions"].into();
            view.inherit(&Inherited::default().with_disabled(disabled));
            let mut ui = Simulator::new(view.compose());
            ui.point_at(Point::new(10., 10.));
            ui.simulate(click());
            assert!(ui.drain().eq((!disabled).then_some(7)));
        }
    }

    #[test]
    fn borrowed_iterators_work_with_different_messages() {
        let label = String::from("name");
        let labels = || [label.as_str()].into_iter().map(text::muted);
        let _: View<'_, u8> = column(labels()).into();
        let _: View<'_, String> = View::new(column(labels()));
        let _: View<'_, bool> = row(labels()).into();
        let _: View<'_, usize> = View::new(row(labels()));
    }
}
