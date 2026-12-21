//! Content that stays in view while its scrollable moves, like CSS
//! `position: sticky`.
//!
//! ```ignore
//! use icedcn::widget::{column, scrollable, sticky};
//!
//! scrollable(column![sticky(header, 0), article])
//! ```

use iced_core::layout;
use iced_core::mouse;
use iced_core::overlay;
use iced_core::renderer;
use iced_core::widget::{self, tree};
use iced_core::{
    Element, Event, Layout, Length, Pixels, Rectangle, Shell, Size, Transformation, Vector, Widget,
};

/// Content held at least `top` below the top of the visible area of the
/// scrollable around it.
pub struct Sticky<W> {
    content: W,
    top: f32,
}

/// Keep `content` at least `top` below the top of the visible area of the
/// scrollable around it.
///
/// It is laid out in place and takes its room there. Once the scrollable
/// moves it past `top`, it is drawn shifted down by the difference. It is
/// always drawn over the widgets after it and takes the pointer first, as
/// CSS's `z-index` above them. Unlike CSS, it is not held inside its
/// parent's box: it stays in view to the end of the scrollable.
pub fn sticky<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
    top: impl Into<Pixels>,
) -> Sticky<Element<'a, Message, Theme, Renderer>> {
    Sticky {
        content: content.into(),
        top: top.into().0,
    }
}

impl<W> Sticky<W> {
    /// How far down the content is drawn, for its in-place `bounds` and the
    /// visible `viewport`, in the same coordinates.
    fn shift(&self, bounds: Rectangle, viewport: Rectangle) -> Vector {
        Vector::new(0.0, (viewport.y + self.top - bounds.y).max(0.0))
    }
}

impl<W> widget::Meta for Sticky<W> {}

// The content is drawn and takes events only through the overlay, which
// exists on every frame. iced draws no overlay on a frame whose last update
// found none, so an overlay that appeared only once the content moved would
// leave it undrawn for the frame it starts to move.
impl<W, Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Sticky<W>
where
    Renderer: iced_core::Renderer,
    W: Widget<Message, Theme, Renderer>,
{
    fn tag(&self) -> tree::Tag {
        self.content.tag()
    }

    fn state(&self) -> tree::State {
        self.content.state()
    }

    fn diff(&mut self, tree: &mut widget::Tree) {
        self.content.diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.size()
    }

    fn layout(&mut self, tree: &mut widget::Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.content.layout(tree, renderer, limits);
    }

    fn update(
        &mut self,
        _tree: &mut widget::Tree,
        _event: &Event,
        _layout: Layout,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
    }

    fn draw(
        &self,
        _tree: &widget::Tree,
        _renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        _layout: Layout,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
    }

    fn mouse_interaction(
        &self,
        _tree: &widget::Tree,
        _layout: Layout,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.content
            .operate(tree, layout, viewport, renderer, operation);
    }

    fn overlay<'a>(
        &'a mut self,
        state: &'a mut widget::Tree,
        layout: Layout,
        _renderer: &Renderer,
        viewport: &Rectangle,
        offset: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'a, Message, Theme, Renderer>> {
        let shift = self.shift(layout.bounds() + offset, *viewport + offset);
        let translation = shift + offset;

        vec![overlay::Element::new(Box::new(Overlay {
            content: &mut self.content,
            state,
            layout,
            viewport: *viewport + offset,
            window,
            transformation: Transformation::translate(translation.x, translation.y),
        }))]
    }
}

struct Overlay<'a, W> {
    content: &'a mut W,
    state: &'a mut widget::Tree,
    layout: Layout,
    viewport: Rectangle,
    window: Size,
    transformation: Transformation,
}

impl<W, Message, Theme, Renderer> overlay::Overlay<Message, Theme, Renderer> for Overlay<'_, W>
where
    Renderer: iced_core::Renderer,
    W: Widget<Message, Theme, Renderer>,
{
    fn update(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        let inverse = self.transformation.inverse();

        self.content.update(
            self.state,
            event,
            self.layout,
            cursor * inverse,
            renderer,
            shell,
            &(self.viewport * inverse),
        );
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        cursor: mouse::Cursor,
    ) {
        let inverse = self.transformation.inverse();

        renderer.with_layer(self.viewport, |renderer| {
            renderer.with_transformation(self.transformation, |renderer| {
                self.content.draw(
                    self.state,
                    renderer,
                    theme,
                    style,
                    self.layout,
                    cursor * inverse,
                    &(self.viewport * inverse),
                );
            });
        });
    }

    fn mouse_interaction(&self, cursor: mouse::Cursor, renderer: &Renderer) -> mouse::Interaction {
        let bounds = self.layout.bounds() * self.transformation;

        if !cursor.is_over(bounds) {
            return mouse::Interaction::None;
        }

        let inverse = self.transformation.inverse();

        self.content.mouse_interaction(
            self.state,
            self.layout,
            cursor * inverse,
            &(self.viewport * inverse),
            renderer,
        )
    }

    fn overlay<'a>(
        &'a mut self,
        renderer: &Renderer,
    ) -> Vec<overlay::Element<'a, Message, Theme, Renderer>> {
        self.content.overlay(
            self.state,
            self.layout,
            renderer,
            &(self.viewport * self.transformation.inverse()),
            self.transformation.translation(),
            self.window,
        )
    }
}
