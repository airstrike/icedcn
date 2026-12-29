//! A heading with a link to its anchor. The link is a `#` in the left gutter
//! and is drawn while the pointer is over the heading.
use crate::Message;
use iced::alignment::Vertical;
use iced::{Event, Size, mouse};
use iced_widget::core::text::{self, Renderer as _};
use iced_widget::core::widget::{Id, Meta, Operation, Tree, tree};
use iced_widget::core::{Layout, Shell, Widget, layout, overlay, renderer};
use icedcn::{Element, Fill, Font, Length, Point, Rectangle, Renderer, Theme, Vector};

/// The widget id of the heading with this anchor.
pub fn id(anchor: &str) -> Id {
    Id::from(format!("#{anchor}"))
}

/// A heading and its `#` mark. A press on the mark publishes `on_press`.
/// The mark is painted and not laid out: it takes no space, and it cannot be
/// selected, copied or found.
pub struct Permalink<'a> {
    pub content: Element<'a, Message, Theme>,
    pub id: Id,
    pub on_press: Message,
    /// The heading's font size and relative line height.
    pub size: f32,
    pub leading: f32,
    pub font: Font,
}

#[derive(Default, Clone, Copy, PartialEq)]
struct Hover {
    heading: bool,
    mark: bool,
}

impl Permalink<'_> {
    /// The mark's box is as high as the first line and an em wide. It ends a
    /// third of an em left of the heading.
    fn mark(&self, bounds: Rectangle) -> Rectangle {
        let width = self.size;
        Rectangle {
            x: bounds.x - self.size / 3.0 - width,
            y: bounds.y,
            width,
            height: self.size * self.leading,
        }
    }

    fn hover(&self, bounds: Rectangle, cursor: mouse::Cursor) -> Hover {
        let mark = self.mark(bounds);
        let row = Rectangle {
            x: mark.x,
            width: bounds.x + bounds.width - mark.x,
            ..bounds
        };
        Hover {
            heading: cursor.is_over(row),
            mark: cursor.is_over(mark),
        }
    }
}

impl Meta for Permalink<'_> {}
impl Widget<Message, Theme, Renderer> for Permalink<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Hover>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(Hover::default())
    }
    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
    }
    fn size(&self) -> Size<Length> {
        Size::new(Fill, self.content.size().height)
    }
    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.content.layout(&mut tree.children[0], renderer, limits);
        let content = tree.children[0].size;
        tree.size = Size::new(limits.resolve_width(Fill, content.width), content.height);
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(Some(&self.id), layout.bounds(), viewport);
        operation.traverse(&mut |operation| {
            if let Some((child, state)) = layout.iter_mut(&mut tree.children).next() {
                self.content
                    .operate(state, child, viewport, renderer, operation);
            }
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
        let bounds = layout.bounds();
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && !shell.is_event_captured()
            && cursor.is_over(self.mark(bounds))
        {
            shell.publish(self.on_press.clone());
            shell.capture_event();
            return;
        }
        if let Some((child, state)) = layout.iter_mut(&mut tree.children).next() {
            self.content
                .update(state, event, child, cursor, renderer, shell, viewport);
        }
        let hover = self.hover(bounds, cursor);
        let last = tree.state.downcast_mut::<Hover>();
        if *last != hover {
            *last = hover;
            shell.request_redraw();
        }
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
        if let Some((child, state)) = layout.iter(&tree.children).next() {
            self.content
                .draw(state, renderer, theme, style, child, cursor, viewport);
        }
        let hover = tree.state.downcast_ref::<Hover>();
        if !hover.heading {
            return;
        }
        let mark = self.mark(layout.bounds());
        let color = if hover.mark {
            theme.neutral.foreground
        } else {
            theme.muted.foreground
        };
        renderer.fill_text(
            text::Text {
                content: "#".to_owned(),
                bounds: mark.size(),
                size: self.size.into(),
                line_height: text::LineHeight::Relative(self.leading),
                font: self.font,
                align_x: text::Alignment::Right,
                align_y: Vertical::Center,
                shaping: text::Shaping::Basic,
                wrapping: text::Wrapping::None,
                ellipsis: text::Ellipsis::default(),
                letter_spacing: Default::default(),
                font_features: Vec::new(),
                font_variations: Vec::new(),
                weight: None,
                hint_factor: None,
            },
            Point::new(mark.x + mark.width, mark.center_y()),
            color.into(),
            *viewport,
        );
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(self.mark(layout.bounds())) {
            return mouse::Interaction::Pointer;
        }
        layout
            .iter(&tree.children)
            .next()
            .map_or(mouse::Interaction::None, |(child, state)| {
                self.content
                    .mouse_interaction(state, child, cursor, viewport, renderer)
            })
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
        match layout.iter_mut(&mut tree.children).next() {
            Some((child, state)) => {
                self.content
                    .overlay(state, child, renderer, viewport, translation, window)
            }
            None => Vec::new(),
        }
    }
}
