//! A layout-only wrapper that constrains its single child to a fixed
//! width-to-height ratio.
//!
//! The widget fills the available width by default and computes the height as `width / ratio`.
//! Apply visual styles directly to its child.
//!
//! ```
//! use iced_widget::{Image, image};
//! use icedcn_widget::{AspectRatio, aspect_ratio};
//!
//! fn photo(handle: image::Handle) -> AspectRatio<Image> {
//!     aspect_ratio(image(handle), 16.0 / 9.0).max_width(384)
//! }
//! ```
//!
//! Use [`AspectRatio::max_width`] to cap the available width, or
//! [`AspectRatio::width`] for an explicit iced length. When the available
//! height is smaller, both axes shrink together to preserve the ratio.

use iced_core::layout;
use iced_core::mouse;
use iced_core::overlay;
use iced_core::renderer;
use iced_core::widget::{Meta, Operation, Tree};
use iced_core::{Element, Event, Layout, Length, Pixels, Rectangle, Shell, Size, Vector, Widget};
use icedcn_core::Theme;

use crate::compose::{Compose, Inherited, View};

/// Constrains a child to the given width divided by height. For example, `16.0 / 9.0` produces
/// a widescreen frame. Use [`AspectRatio::width`] or [`AspectRatio::max_width`] to control its
/// width.
///
/// An iced child implements [`Widget`] directly. For an icedcn child, convert the
/// aspect ratio into a [`View`] to pass down inherited settings before layout.
pub struct AspectRatio<W> {
    content: W,
    ratio: f32,
    width: Length,
    max_width: f32,
}

impl<W> AspectRatio<W> {
    /// Wrap `content` and constrain it to the given `width / height` ratio.
    pub fn new(content: W, ratio: f32) -> Self {
        Self {
            content,
            ratio,
            width: Length::Fill,
            max_width: f32::INFINITY,
        }
    }

    fn map_content<C>(self, f: impl FnOnce(W) -> C) -> AspectRatio<C> {
        AspectRatio {
            content: f(self.content),
            ratio: self.ratio,
            width: self.width,
            max_width: self.max_width,
        }
    }

    /// Set the width policy for this aspect_ratio box. Defaults to
    /// `Length::Fill`. Use `Length::Fixed(n)` for an explicit pixel width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Cap the resolved width in logical pixels.
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = max_width.into().0;
        self
    }
}

/// Constrain the child to a width-to-height ratio, such as `16.0 / 9.0`.
pub fn aspect_ratio<W>(content: W, ratio: f32) -> AspectRatio<W> {
    AspectRatio::new(content, ratio)
}

impl<W> Meta for AspectRatio<W> {}

impl<W, Message, Theme, Renderer> Widget<Message, Theme, Renderer> for AspectRatio<W>
where
    Renderer: iced_core::Renderer,
    W: Widget<Message, Theme, Renderer>,
{
    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        let ratio = if self.ratio.is_finite() && self.ratio > 0.0 {
            self.ratio
        } else {
            1.0
        };
        // A ratio projects the available width into a height even inside a
        // shrink-width parent. A completely unbounded width has no projection.
        let bounds = limits.width(self.width).bounds();
        let width = bounds.width.min(self.max_width).max(0.0);
        let width = if width.is_finite() { width } else { 0.0 };
        let child_size = Size::new(width, bounds.height.max(0.0)).ratio(ratio);

        let child_limits = layout::Limits::new(child_size, child_size);
        let child = &mut tree.children[0];
        self.content.layout(child, renderer, &child_limits);
        child.translation = Vector::ZERO;

        tree.size = child_size;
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
        let (layout, tree) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("aspect ratio has a child");

        self.content
            .update(tree, event, layout, cursor, renderer, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let (layout, tree) = layout
            .iter(&tree.children)
            .next()
            .expect("aspect ratio has a child");

        self.content
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (layout, tree) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("aspect ratio has a child");

        self.content
            .operate(tree, layout, viewport, renderer, operation);
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        renderer_style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (layout, tree) = layout
            .iter(&tree.children)
            .next()
            .expect("aspect ratio has a child");

        self.content.draw(
            tree,
            renderer,
            theme,
            renderer_style,
            layout,
            cursor,
            viewport,
        );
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
        let (layout, tree) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("aspect ratio has a child");

        self.content
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}

// Keep native iced widgets concrete. Only icedcn parents need a View to
// pass inherited properties to the child before it becomes an Element.
impl<'a, W, Message: 'a, Renderer: iced_core::Renderer + 'a> From<AspectRatio<W>>
    for View<'a, Message, Theme, Renderer>
where
    W: Into<View<'a, Message, Theme, Renderer>>,
{
    fn from(widget: AspectRatio<W>) -> Self {
        View::new(widget.map_content(Into::into))
    }
}

impl<'a, W, Message: 'a, Renderer: iced_core::Renderer + 'a> From<AspectRatio<W>>
    for Element<'a, Message, Theme, Renderer>
where
    W: Into<View<'a, Message, Theme, Renderer>>,
{
    fn from(widget: AspectRatio<W>) -> Self {
        widget.map_content(|child| child.into().compose())._boxed()
    }
}

impl<W, Message, Renderer> Compose<Message, Theme, Renderer> for AspectRatio<W>
where
    W: Compose<Message, Theme, Renderer>,
    Renderer: iced_core::Renderer,
{
    fn inherit(&mut self, inherited: &Inherited) {
        self.content.inherit(inherited);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        self.map_content(|child| Box::new(child).compose())._boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::{AspectRatio, aspect_ratio};
    use crate::{Inherited, View, button, container};
    use iced_core::Length::Fill;
    use iced_core::widget::Id;
    use iced_core::{Element, Length, Point, Size};
    use iced_test::Simulator;
    use iced_test::simulator::click;
    use iced_widget::{Image, Space, image};
    use icedcn_core::Theme;

    #[test]
    fn a_photo_works_with_different_message_types() {
        fn photo() -> AspectRatio<Image> {
            aspect_ratio(image("photo.png"), 16.0 / 9.0)
        }

        let _: View<'_, bool> = photo().into();
        let _: View<'_, String> = View::new(photo());
        let _: Simulator<'_, u32, Theme, ()> = Simulator::new(photo());
    }

    #[test]
    fn a_native_child_forwards_its_message_without_a_view() {
        let child = iced_widget::button(Space::new().width(40).height(40)).on_press(42);
        let mut ui: Simulator<'_, i32, Theme, ()> =
            Simulator::new(aspect_ratio(child, 1.0).width(64));
        ui.point_at(Point::new(10.0, 10.0));
        ui.simulate(click());
        assert_eq!(ui.drain().collect::<Vec<_>>(), [42]);
    }

    #[test]
    fn an_oversized_or_bounded_width_respects_its_available_space() {
        for (width, expected) in [(384.into(), 200.0), (Length::Fill.max(80), 80.0)] {
            let id = Id::unique();
            let child = container(Space::new())
                .id(id.clone())
                .width(Fill)
                .height(Fill);
            let content: Element<'_, (), Theme, iced_widget::Renderer> =
                aspect_ratio(child, 2.0).width(width).into();
            let mut ui = Simulator::with_size(Default::default(), Size::new(200.0, 300.0), content);
            let bounds = ui.find(id).unwrap().bounds();
            assert_eq!(bounds.size(), Size::new(expected, expected / 2.0));
        }
    }

    #[test]
    fn an_icedcn_child_respects_inherited_disabled_state() {
        let message = String::from("pressed");
        for disabled in [false, true] {
            let child = button(Space::new().width(40).height(40)).on_press(message.as_str());
            let mut content: View<'_, &str> = aspect_ratio(child, 1.0).width(64).into();
            content.inherit(&Inherited::default().with_disabled(disabled));
            let mut ui = Simulator::new(content.compose());
            ui.point_at(Point::new(10.0, 10.0));
            ui.simulate(click());
            assert!(ui.drain().eq((!disabled).then_some("pressed")));
        }
    }
}
