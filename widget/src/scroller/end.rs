//! The control above the end of a transcript stays mounted while it is hidden,
//! and fades as one surface.
use crate::View;
use crate::animation::cubic_bezier;
use iced_core::Length::Fill;
use iced_core::animation::Easing;
use iced_core::time::Instant;
use iced_core::widget::operation::{black_box, focusable};
use iced_core::widget::{Meta, Operation, Tree, tree};
use iced_core::{
    Animation, Element, Event, Layout, Length, Rectangle, Shell, Size, Transformation, Vector,
    Widget, layout, mouse, overlay, renderer, touch, window,
};
use iced_widget::Renderer;
use icedcn_core::Theme;
use std::slice;

/// The room between the control and the end of the viewport.
const GAP: f32 = 16.0;

/// A control for use above a scroller in an iced stack. `visible` is the
/// reader's `can_scroll_down`.
pub(super) struct End<'a, Message> {
    pub visible: bool,
    pub control: View<'a, Message>,
}

impl<'a, Message: 'a> End<'a, Message> {
    pub fn compose(self) -> Element<'a, Message, Theme, Renderer> {
        Layer {
            visible: self.visible,
            content: self.control.compose(),
        }
        ._boxed()
    }
}

struct Layer<W> {
    visible: bool,
    content: W,
}

struct State {
    timeline: Animation<f32>,
    opacity: f32,
}

impl State {
    /// Head for `show` and advance to `now`. Returns whether the fade still runs.
    fn advance(&mut self, show: bool, now: Instant) -> bool {
        let target = f32::from(show);
        if self.timeline.value() != target {
            let current = Animation::new(self.timeline.interpolate(now));
            self.timeline = if show {
                current
                    .quick()
                    .easing(Easing::Custom(|x| cubic_bezier(0.23, 1., 0.32, 1., x)))
            } else {
                current
                    .slow()
                    .easing(Easing::Custom(|x| cubic_bezier(0.7, 0., 0.84, 0., x)))
            }
            .go(target, now);
        }
        self.opacity = self.timeline.interpolate(now);
        self.timeline.is_animating(now)
    }
}

/// Paint `draw` at `opacity`. WGPU composites it as one group. The software
/// renderer has no groups, so there it fades through the theme's colors.
#[cfg_attr(not(feature = "wgpu"), expect(unused_variables))]
fn fade(
    renderer: &mut Renderer,
    theme: &Theme,
    style: &renderer::Style,
    bounds: Rectangle,
    opacity: f32,
    draw: impl FnOnce(&mut Renderer, &Theme, &renderer::Style),
) {
    #[cfg(feature = "wgpu")]
    if crate::switch::supports_opacity(renderer) {
        use iced_core::Renderer as _;
        // Whole pixels keep the group's texture aligned with the screen.
        let (x, y) = (bounds.x.floor(), bounds.y.floor());
        let group = Rectangle {
            x,
            y,
            width: (bounds.x + bounds.width).ceil() - x,
            height: (bounds.y + bounds.height).ceil() - y,
        };
        renderer.start_opacity(group, opacity);
        draw(renderer, theme, style);
        renderer.end_opacity();
        return;
    }
    let style = renderer::Style {
        text_color: style.text_color.scale_alpha(opacity),
    };
    draw(renderer, &theme.faded(opacity), &style);
}

impl<W> Meta for Layer<W> {}

impl<Message, W: Widget<Message, Theme, Renderer>> Widget<Message, Theme, Renderer> for Layer<W> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            timeline: Animation::new(0.0),
            opacity: 0.0,
        })
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(slice::from_mut(&mut self.content));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Fill, Fill)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        let size = limits.resolve(Fill, Fill, Size::ZERO);
        let content = &mut tree.children[0];
        self.content
            .layout(content, renderer, &layout::Limits::new(Size::ZERO, size));
        content.translation = Vector::new(
            (size.width - content.size.width) / 2.0,
            size.height - content.size.height - GAP,
        );
        tree.size = size;
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if !self.visible {
            return;
        }
        let (layout, tree) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("diff mounts the content");
        self.content
            .operate(tree, layout, viewport, renderer, operation);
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
        let state = tree.state.downcast_mut::<State>();
        let (layout, content) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("diff mounts the content");

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let was_shown = state.timeline.value() == 1.0;
            if state.advance(self.visible, *now) {
                shell.request_redraw();
            }
            if was_shown && !self.visible {
                // A hidden control must not keep the keyboard.
                self.content.operate(
                    content,
                    layout,
                    viewport,
                    renderer,
                    &mut black_box(&mut focusable::unfocus::<()>()),
                );
            }
            if !self.visible && state.opacity <= 0.0 {
                return;
            }
        } else if !self.visible {
            return;
        }

        let cursor = if self.visible {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        self.content
            .update(content, event, layout, cursor, renderer, shell, viewport);

        // Rows below the control must not take its presses. The wheel passes
        // through, as the control can appear under the pointer mid-scroll.
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
        ) && cursor.is_over(layout.bounds())
        {
            shell.capture_event();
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
        use iced_core::Renderer as _;

        let opacity = tree.state.downcast_ref::<State>().opacity;
        let Some(bounds) = layout.bounds().intersection(viewport) else {
            return;
        };
        if opacity <= 0.0 {
            return;
        }
        let (layout, content) = layout
            .iter(&tree.children)
            .next()
            .expect("diff mounts the content");
        let cursor = if self.visible {
            cursor
        } else {
            mouse::Cursor::Unavailable
        };
        if opacity >= 1.0 {
            self.content
                .draw(content, renderer, theme, style, layout, cursor, viewport);
            return;
        }

        // It rises by its own height and grows from 95%.
        let center = layout.bounds().center();
        let slide = layout.bounds().height * (1.0 - opacity);
        let transform = Transformation::translate(center.x, center.y + slide)
            * Transformation::scale(0.95 + 0.05 * opacity)
            * Transformation::translate(-center.x, -center.y);
        let viewport = *viewport * transform.inverse();
        fade(
            renderer,
            theme,
            style,
            bounds,
            opacity,
            |renderer, theme, style| {
                renderer.with_transformation(transform, |renderer| {
                    self.content
                        .draw(content, renderer, theme, style, layout, cursor, &viewport);
                });
            },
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
        if !self.visible {
            return mouse::Interaction::default();
        }
        let (layout, tree) = layout
            .iter(&tree.children)
            .next()
            .expect("diff mounts the content");
        self.content
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        if !self.visible {
            return Vec::new();
        }
        let (layout, tree) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("diff mounts the content");
        self.content
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}
