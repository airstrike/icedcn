//! The widget behind [`Dialog`](super::Dialog) and
//! [`Sheet`](crate::sheet::Sheet): it lays out its base content in place and,
//! while open, its panel in an overlay above a backdrop.
//!
//! The overlay is modal: it captures every pointer event, and closes the
//! dialog on a press outside the panel, on `Escape`, or when a
//! [`signal::marker`] inside the panel records [`Signal::Close`] (a `DialogClose`).

use crate::core::keyboard;
use crate::core::keyboard::key;
use crate::core::layout;
use crate::core::mouse;
use crate::core::overlay;
use crate::core::renderer;
use crate::core::time::{Duration, Instant};
use crate::core::touch;
use crate::core::widget::tree::{self, Tree};
use crate::core::widget::{Meta, Operation};
use crate::core::{
    Background, Color, Element, Event, Layout, Length, Rectangle, Shell, Size, Vector, Widget,
};
use crate::core::{Point, Transformation, window};
use crate::operation::focus;
use crate::signal;

/// What a dialog's markers signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// A trigger was pressed.
    Open,
    /// A close button was pressed.
    Close,
}

/// Where the panel sits in the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
    /// Centered, at most `max_width` wide (a dialog).
    Center {
        /// The panel's maximum width.
        max_width: f32,
    },
    /// Pinned to a window edge (a sheet).
    Side(Side),
}

/// The window edge a sheet slides in from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    /// Full width, at the top.
    Top,
    /// Full height, on the right.
    #[default]
    Right,
    /// Full width, at the bottom.
    Bottom,
    /// Full height, on the left.
    Left,
}

/// Base content plus an optional modal panel.
pub struct Modal<'a, Message, Theme, B, P> {
    base: B,
    panel: Option<P>,
    placement: Placement,
    on_close: Box<dyn Fn() -> Message + 'a>,
    dismiss_outside: bool,
    closing: Option<(Instant, fn() -> Message)>,
    animated: bool,
    drawer_height: Option<f32>,
    side_width: Option<f32>,
    sheet_height: f32,
    margin: f32,
    top: Option<f32>,
    backdrop: bool,
    scrim: fn(&Theme) -> Color,
}

impl<'a, Message, Theme, B, P> Modal<'a, Message, Theme, B, P> {
    /// Show `base` in place and, when `panel` is `Some`, the panel above
    /// everything; `on_close` is published when the panel is dismissed.
    pub fn new(base: B, panel: Option<P>, placement: Placement, on_close: Message) -> Self
    where
        Message: Clone + 'a,
    {
        Self::with_close(base, panel, placement, move || on_close.clone())
    }
    pub(crate) fn with_close(
        base: B,
        panel: Option<P>,
        placement: Placement,
        on_close: impl Fn() -> Message + 'a,
    ) -> Self {
        Self {
            base,
            panel,
            placement,
            on_close: Box::new(on_close),
            dismiss_outside: true,
            closing: None,
            animated: false,
            drawer_height: None,
            side_width: None,
            sheet_height: 1.,
            margin: 16.,
            top: None,
            backdrop: true,
            scrim: |_| Color::BLACK.scale_alpha(0.1),
        }
    }

    pub(crate) fn side_width(mut self, width: f32) -> Self {
        self.side_width = Some(width);
        self
    }
    pub(crate) fn top(mut self, fraction: Option<f32>) -> Self {
        self.top = fraction;
        self
    }

    pub(super) fn margin(mut self, margin: f32) -> Self {
        self.margin = margin;
        self
    }
    pub(super) fn backdrop(mut self, visible: bool, scrim: fn(&Theme) -> Color) -> Self {
        self.scrim = scrim;
        self.backdrop = visible;
        self
    }
    pub(super) fn animation(mut self, at: Option<Instant>, exited: fn() -> Message) -> Self {
        self.animated = true;
        self.closing = at.map(|instant| (instant, exited));
        self
    }
    pub(super) fn side_height(mut self, height: Option<f32>, sheet_height: f32) -> Self {
        self.sheet_height = sheet_height;
        self.drawer_height = height;
        self
    }
    fn open(&self) -> bool {
        self.panel.is_some() && self.closing.is_none()
    }
    /// Whether a press outside the panel dismisses it (on by default; an
    /// alert dialog only closes from its own actions and `Escape`).
    pub fn dismiss_outside(mut self, dismiss: bool) -> Self {
        self.dismiss_outside = dismiss;
        self
    }
}

#[derive(Default)]
struct Focus {
    mounted: bool,
    opened: Option<Instant>,
    placement: Option<Placement>,
    enter: bool,
    restore: Option<usize>,
    /// Whether the last press was a pointer's, which focus moved by opening
    /// or closing copies: no ring after a click, a ring after a key.
    pointer: bool,
    drag: Option<(touch::Finger, Point)>,
}

impl<Message, Theme, B, P> Meta for Modal<'_, Message, Theme, B, P> {}

impl<Message, Theme, Renderer, B, P> Widget<Message, Theme, Renderer>
    for Modal<'_, Message, Theme, B, P>
where
    Renderer: crate::core::Renderer,
    B: Widget<Message, Theme, Renderer>,
    P: Widget<Message, Theme, Renderer>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Focus>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(Focus::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        let focus = tree.state.downcast_mut::<Focus>();
        let open = self.open();
        if open && (!focus.mounted || focus.placement != Some(self.placement)) {
            focus.enter = true;
            if self.animated && matches!(self.placement, Placement::Center { .. }) {
                focus.opened = Some(Instant::now());
            }
        }
        focus.mounted = open;
        focus.placement = Some(self.placement);
        // Child zero holds the base. Closing drops the panel’s widget tree, so it starts fresh
        // next time.
        if tree.children.is_empty() {
            tree.children.push(Tree::new(&self.base));
        }
        tree.children[0].diff(&mut self.base);
        if let Some(panel) = &mut self.panel {
            if tree.children.len() == 1 {
                tree.children.push(Tree::new(panel));
            }
            tree.children[1].diff(panel);
        } else {
            tree.children.truncate(1);
        }
    }

    fn size(&self) -> Size<Length> {
        self.base.size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.base.layout(&mut tree.children[0], renderer, limits);
        tree.size = tree.children[0].size;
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
        let (child_layout, child_tree) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("a modal has its base");

        if self.open() {
            if matches!(event, Event::Keyboard(_)) {
                return;
            }
        } else {
            let focus = tree.state.downcast_mut::<Focus>();
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(_))
                | Event::Touch(touch::Event::FingerPressed { .. })
                    if cursor.is_over(child_layout.bounds()) =>
                {
                    focus.pointer = true;
                }
                Event::Keyboard(keyboard::Event::KeyPressed { key, .. })
                    if !focus::is_modifier(key) =>
                {
                    focus.pointer = false;
                }
                _ => {}
            }
        }
        self.base.update(
            child_tree,
            event,
            child_layout,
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
        let (child_layout, child_tree) = layout
            .iter(&tree.children)
            .next()
            .expect("a modal has its base");

        self.base.draw(
            child_tree,
            renderer,
            theme,
            style,
            child_layout,
            cursor,
            viewport,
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
        let (child_layout, child_tree) = layout
            .iter(&tree.children)
            .next()
            .expect("a modal has its base");

        self.base
            .mouse_interaction(child_tree, child_layout, cursor, viewport, renderer)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (child_layout, child_tree) = layout
            .iter_mut(&mut tree.children)
            .next()
            .expect("a modal has its base");

        if !self.open() {
            self.base
                .operate(child_tree, child_layout, viewport, renderer, operation);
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
        let (base_tree, panel_tree) = tree.children.split_at_mut(1);

        let (child_layout, base_tree) = layout
            .iter_mut(base_tree)
            .next()
            .expect("a modal has its base");

        let focus = tree.state.downcast_mut::<Focus>();
        if focus.enter && self.open() {
            let count = focus::count(|op| {
                self.base
                    .operate(base_tree, child_layout, viewport, renderer, op)
            });
            focus.restore = count
                .focused
                .or(focus.restore)
                .or((count.total > 0).then_some(0));
            self.base.operate(
                base_tree,
                child_layout,
                viewport,
                renderer,
                &mut focus::select(None),
            );
        } else if !self.open()
            && let Some(index) = focus.restore.take()
        {
            self.base.operate(
                base_tree,
                child_layout,
                viewport,
                renderer,
                &mut focus::restore(Some(index), !focus.pointer),
            );
        }
        let mut overlays = self.base.overlay(
            base_tree,
            child_layout,
            renderer,
            viewport,
            translation,
            window,
        );

        if let (Some(panel), Some(panel_tree)) = (&mut self.panel, panel_tree.first_mut()) {
            let limits = match self.placement {
                Placement::Center { max_width } => layout::Limits::new(
                    Size::ZERO,
                    Size::new(
                        (window.width - 2. * self.margin).min(max_width).max(0.0),
                        (window.height - 2. * self.margin).max(0.0),
                    ),
                ),
                Placement::Side(Side::Left | Side::Right) => {
                    let width = self.side_width.map_or_else(
                        || {
                            if window.width < 640. && self.drawer_height.is_none() {
                                window.width * 0.75
                            } else {
                                (window.width * 0.75).min(384.)
                            }
                        },
                        |width| width.min(window.width),
                    );
                    layout::Limits::new(
                        Size::new(width, window.height),
                        Size::new(width, window.height),
                    )
                }
                // `h-auto`: the content's height, up to the window's.
                Placement::Side(Side::Top | Side::Bottom) => layout::Limits::new(
                    Size::new(window.width, 0.0),
                    Size::new(
                        window.width,
                        window.height * self.drawer_height.unwrap_or(self.sheet_height),
                    ),
                ),
            };

            panel.layout(panel_tree, renderer, &limits);
            let size = panel_tree.size;

            let position = match self.placement {
                Placement::Center { .. } => [
                    (window.width - size.width) / 2.0,
                    self.top
                        .map_or((window.height - size.height) / 2.0, |fraction| {
                            (window.height * fraction)
                                .min(window.height - self.margin - size.height)
                                .max(self.margin)
                        }),
                ],
                Placement::Side(Side::Left | Side::Top) => [0.0, 0.0],
                Placement::Side(Side::Right) => [window.width - size.width, 0.0],
                Placement::Side(Side::Bottom) => [0.0, window.height - size.height],
            };

            let layout = Layout::new(size).move_to(position);
            if std::mem::take(&mut focus.enter) {
                focus::enter(0, !focus.pointer, |operation| {
                    panel.operate(
                        panel_tree,
                        layout,
                        &Rectangle::with_size(window),
                        renderer,
                        operation,
                    );
                });
            }
            overlays.push(overlay::Element::new(Box::new(Panel {
                panel,
                tree: panel_tree,
                layout,
                window,
                on_close: self.on_close.as_ref(),
                dismiss_outside: self.dismiss_outside,
                closing: self.closing,
                opened: focus.opened,
                placement: self.placement,
                backdrop: self.backdrop,
                scrim: self.scrim,
                sheet: matches!(self.placement, Placement::Side(_))
                    && self.drawer_height.is_none()
                    && self.side_width.is_none(),
                drag: self.drawer_height.map(|_| &mut focus.drag),
                pointer: &mut focus.pointer,
            })));
        }

        overlays
    }
}

impl<'a, Message, Theme, Renderer, B, P> From<Modal<'a, Message, Theme, B, P>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: crate::core::Renderer + 'a,
    B: Widget<Message, Theme, Renderer> + 'a,
    P: Widget<Message, Theme, Renderer> + 'a,
{
    fn from(modal: Modal<'a, Message, Theme, B, P>) -> Self {
        modal._boxed()
    }
}

/// The open panel, drawn above a backdrop covering the window.
struct Panel<'b, Message, Theme, P> {
    panel: &'b mut P,
    tree: &'b mut Tree,
    layout: Layout,
    window: Size,
    on_close: &'b dyn Fn() -> Message,
    dismiss_outside: bool,
    closing: Option<(Instant, fn() -> Message)>,
    opened: Option<Instant>,
    placement: Placement,
    backdrop: bool,
    scrim: fn(&Theme) -> Color,
    sheet: bool,
    drag: Option<&'b mut Option<(touch::Finger, Point)>>,
    pointer: &'b mut bool,
}

impl<Message, Theme, P> Panel<'_, Message, Theme, P> {
    fn duration(&self) -> Duration {
        Duration::from_millis(match self.placement {
            Placement::Center { .. } => 100,
            Placement::Side(_) if self.sheet => 200,
            Placement::Side(_) => 150,
        })
    }
}

impl<Message, Theme, Renderer, P: Widget<Message, Theme, Renderer>>
    overlay::Overlay<Message, Theme, Renderer> for Panel<'_, Message, Theme, P>
where
    Renderer: crate::core::Renderer,
{
    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        cursor: mouse::Cursor,
    ) {
        let viewport = Rectangle::with_size(self.window);

        let duration = self.duration().as_secs_f32();
        let progress = if let Some((start, _)) = self.closing {
            (start.elapsed().as_secs_f32() / duration).min(1.)
        } else {
            self.opened.map_or(0., |start| {
                (1. - start.elapsed().as_secs_f32() / duration).max(0.)
            })
        };
        if progress >= 1. {
            return;
        }
        let bounds = self.layout.bounds();
        let distance = if self.sheet {
            Size::new(40., 40.)
        } else {
            bounds.size()
        };
        let transform = match self.placement {
            Placement::Center { .. } => {
                let center = bounds.center();
                Transformation::translate(center.x, center.y)
                    * Transformation::scale(1. - 0.05 * progress)
                    * Transformation::translate(-center.x, -center.y)
            }
            Placement::Side(Side::Left) => {
                Transformation::translate(-distance.width * progress, 0.)
            }
            Placement::Side(Side::Right) => {
                Transformation::translate(distance.width * progress, 0.)
            }
            Placement::Side(Side::Top) => {
                Transformation::translate(0., -distance.height * progress)
            }
            Placement::Side(Side::Bottom) => {
                Transformation::translate(0., distance.height * progress)
            }
        };
        renderer.with_layer(viewport, |renderer| {
            // nova `bg-black/10`.
            if self.backdrop {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: viewport,
                        ..renderer::Quad::default()
                    },
                    Background::Color((self.scrim)(theme).scale_alpha(1. - progress)),
                );
            }

            renderer.with_transformation(transform, |renderer| {
                self.panel.draw(
                    self.tree,
                    renderer,
                    theme,
                    style,
                    self.layout,
                    cursor,
                    &viewport,
                )
            });
        });
    }

    fn operate(&mut self, renderer: &Renderer, operation: &mut dyn Operation) {
        if self.closing.is_some() {
            return;
        }
        self.panel.operate(
            self.tree,
            self.layout,
            &Rectangle::with_size(self.window),
            renderer,
            operation,
        );
    }

    fn update(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Some((start, exited)) = &self.closing {
            if let Event::Window(window::Event::RedrawRequested(now)) = event {
                if now.saturating_duration_since(*start) >= self.duration() {
                    shell.publish(exited());
                } else {
                    shell.request_redraw();
                }
            }
            return;
        }
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && self
                .opened
                .is_some_and(|start| now.saturating_duration_since(start) < self.duration())
        {
            shell.request_redraw();
        }
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. })
                if !focus::is_modifier(key) =>
            {
                *self.pointer = false;
            }
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                *self.pointer = true;
            }
            _ => {}
        }
        if let Some(drag) = self.drag.as_deref_mut() {
            match *event {
                Event::Touch(touch::Event::FingerPressed { id, position, .. })
                    if self.layout.bounds().contains(position) =>
                {
                    *drag = Some((id, position))
                }
                Event::Touch(touch::Event::FingerLost { id, .. })
                    if drag.is_some_and(|(finger, _)| finger == id) =>
                {
                    *drag = None
                }
                Event::Touch(touch::Event::FingerLifted { id, position, .. })
                    if drag.is_some_and(|(finger, _)| finger == id) =>
                {
                    if let Some((_, start)) = drag.take() {
                        let delta = position - start;
                        let (distance, cross) = match self.placement {
                            Placement::Side(Side::Bottom) => (delta.y, delta.x),
                            Placement::Side(Side::Top) => (-delta.y, delta.x),
                            Placement::Side(Side::Left) => (-delta.x, delta.y),
                            Placement::Side(Side::Right) => (delta.x, delta.y),
                            _ => (0., 0.),
                        };
                        if distance > 64. && distance > cross.abs() * 1.5 {
                            shell.publish((self.on_close)());
                            shell.capture_event();
                            return;
                        }
                    }
                }
                _ => {}
            }
        }
        let viewport = Rectangle::with_size(self.window);

        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key::Named::Tab),
            modifiers,
            ..
        }) = event
        {
            let count = focus::count(|op| {
                self.panel
                    .operate(self.tree, self.layout, &viewport, renderer, op)
            });
            self.panel.operate(
                self.tree,
                self.layout,
                &viewport,
                renderer,
                &mut focus::select(focus::adjacent(count, modifiers.shift())),
            );
            shell.request_redraw();
            shell.capture_event();
            return;
        }
        self.panel.update(
            self.tree,
            event,
            self.layout,
            cursor,
            renderer,
            shell,
            &viewport,
        );

        let mut drain = signal::drain::<Signal>();
        self.panel
            .operate(self.tree, self.layout, &viewport, renderer, &mut drain);

        let mut close = drain.into_signals().contains(&Signal::Close);

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                close |= self.dismiss_outside && !cursor.is_over(self.layout.bounds());
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key::Named::Escape),
                ..
            }) => {
                close = true;
            }
            _ => {}
        }

        if close {
            shell.publish((self.on_close)());
        }

        // Modal: nothing below the backdrop sees the pointer.
        if matches!(
            event,
            Event::Mouse(_) | Event::Touch(_) | Event::Keyboard(_)
        ) {
            shell.capture_event();
        }
    }

    fn mouse_interaction(&self, cursor: mouse::Cursor, renderer: &Renderer) -> mouse::Interaction {
        if self.closing.is_some() {
            return mouse::Interaction::None;
        }
        let interaction = self.panel.mouse_interaction(
            self.tree,
            self.layout,
            cursor,
            &Rectangle::with_size(self.window),
            renderer,
        );

        // The backdrop covers the window, so the base never sees the cursor.
        if interaction == mouse::Interaction::None {
            mouse::Interaction::Idle
        } else {
            interaction
        }
    }

    fn overlay<'c>(
        &'c mut self,
        renderer: &Renderer,
    ) -> Vec<overlay::Element<'c, Message, Theme, Renderer>> {
        if self.closing.is_some() {
            return Vec::new();
        }
        self.panel.overlay(
            self.tree,
            self.layout,
            renderer,
            &Rectangle::with_size(self.window),
            Vector::ZERO,
            self.window,
        )
    }
}
