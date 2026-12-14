//! Buttons allow your users to perform actions by pressing them.
//!
//! This is a sweetened version of `iced`'s [`button`] with additional support
//! for focus tracking:
//!
//! - [`Button::on_focus`] — Emit a message when the button gains focus
//! - [`Button::on_blur`] — Emit a message when the button loses focus
//!
//! The button is enabled unless [`Button::disabled`] is set. An enabled
//! button is focusable, responds to `Enter` and `Space` keys when focused,
//! and captures presses even without an [`Button::on_press`] message, so a
//! wrapping marker (a trigger) can observe the activation.
//!
//! [`button`]: https://docs.iced.rs/iced/widget/button/
//!
//! # Example
//! ```no_run
//! # mod iced { pub mod widget { pub use iced_widget::*; } pub use iced_widget::Renderer; pub use iced_widget::core::*; }
//! # use iced::widget::Widget;
//! # pub type State = ();
//! use iced::widget::button;
//!
//! #[derive(Clone)]
//! enum Message {
//!     ButtonPressed,
//! }
//!
//! fn view(state: &State) -> impl Widget<Message> {
//!     button("Press me!").on_press(Message::ButtonPressed)
//! }
//! ```
use super::group::{Join, join};
use std::time::Duration;

use crate::core::Animation;
use crate::core::animation::Easing;
use crate::core::border::{self, Border};
use crate::core::keyboard;
use crate::core::keyboard::key;
use crate::core::layout;
use crate::core::mouse;
use crate::core::overlay;
use crate::core::renderer;
use crate::core::theme::palette;
use crate::core::time::Instant;
use crate::core::touch;
use crate::core::widget;
use crate::core::widget::Operation;
use crate::core::widget::operation;
use crate::core::widget::tree::{self, Tree};
use crate::core::window;
use crate::core::{
    Background, Color, Element, Event, Layout, Length, Padding, Rectangle, Shadow, Shell, Size,
    Theme, Vector, Widget,
};
use crate::operation::focus;

/// A generic widget that produces a message when pressed.
///
/// This is a sweetened version of [`iced`'s `Button`] with support for
/// [`on_focus`] and [`on_blur`] messages. The button participates in
/// tab-based focus navigation when enabled.
///
/// [`iced`'s `Button`]: https://docs.iced.rs/iced/widget/button/struct.Button.html
/// [`on_focus`]: Button::on_focus
/// [`on_blur`]: Button::on_blur
///
/// # Example
/// ```no_run
/// # mod iced { pub mod widget { pub use iced_widget::*; } pub use iced_widget::Renderer; pub use iced_widget::core::*; }
/// # use iced::widget::Widget;
/// # pub type State = ();
/// use iced::widget::button;
///
/// #[derive(Clone)]
/// enum Message {
///     ButtonPressed,
/// }
///
/// fn view(state: &State) -> impl Widget<Message> {
///     button("Press me!").on_press(Message::ButtonPressed)
/// }
/// ```
///
/// A [`Button`] is disabled only through [`Button::disabled`]; one without
/// an [`Button::on_press`] message stays interactive and publishes nothing:
///
/// ```no_run
/// # mod iced { pub mod widget { pub use iced_widget::*; } pub use iced_widget::Renderer; pub use iced_widget::core::*; }
/// # use iced::widget::Widget;
/// # pub type State = ();
/// use iced::widget::button;
///
/// #[derive(Clone)]
/// enum Message {
///     ButtonPressed,
/// }
///
/// fn view(state: &State) -> impl Widget<Message> {
///     button("I publish nothing")
/// }
/// ```
pub struct Button<'a, Message, Theme = iced_widget::Theme, Renderer = iced_widget::Renderer>
where
    Renderer: crate::core::Renderer,
    Theme: Catalog,
{
    content: Element<'a, Message, Theme, Renderer>,
    on_press: Option<OnPress<'a, Message>>,
    disabled: bool,
    on_focus: Option<Message>,
    on_blur: Option<Message>,
    id: Option<widget::Id>,
    width: Length,
    height: Length,
    padding: Padding,
    /// Transparent margin between the button's bounds (used for hit testing
    /// and hover detection) and the painted bg/border. Lets a parent column
    /// keep `spacing(0)` so adjacent buttons share boundaries (continuous
    /// hover) while the visible fills sit apart by `inset.top + inset.bottom`.
    inset: Padding,
    clip: bool,
    translate: bool,
    animate_hover: bool,
    border_box: bool,
    join: Option<Join>,
    interaction: Option<mouse::Interaction>,
    class: Theme::Class<'a>,
    decoration: Option<Decoration<'a, Theme>>,
    status: Option<Status>,
}

enum OnPress<'a, Message> {
    Direct(Message),
    Closure(Box<dyn Fn() -> Message + 'a>),
}

impl<Message: Clone> OnPress<'_, Message> {
    fn get(&self) -> Message {
        match self {
            OnPress::Direct(message) => message.clone(),
            OnPress::Closure(f) => f(),
        }
    }
}

impl<'a, Message, Theme, Renderer> Button<'a, Message, Theme, Renderer>
where
    Renderer: crate::core::Renderer,
    Theme: Catalog,
{
    /// Creates a new [`Button`] with the given content.
    pub fn new(content: impl Widget<Message, Theme, Renderer> + 'a) -> Self {
        Button {
            content: content._boxed(),
            on_press: None,
            disabled: false,
            on_focus: None,
            on_blur: None,
            id: Some(widget::Id::unique()),
            width: Length::Fit,
            height: Length::Fit,
            padding: DEFAULT_PADDING,
            inset: Padding::ZERO,
            clip: false,
            translate: true,
            animate_hover: true,
            border_box: false,
            join: None,
            interaction: None,
            class: Theme::default(),
            decoration: None,
            status: None,
        }
    }

    pub(crate) fn join(mut self, join: Option<Join>) -> Self {
        self.join = join;
        self
    }

    /// Sets the width of the [`Button`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the height of the [`Button`].
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the [`Padding`] of the [`Button`].
    pub fn padding<P: Into<Padding>>(mut self, padding: P) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets a transparent inset between the button's bounds (hit-test +
    /// hover region) and the painted bg/border. Lets a parent column keep
    /// `spacing(0)` so adjacent buttons share boundaries (continuous
    /// hover, no dead-zone gap) while the visible fills sit apart by
    /// `inset.top + inset.bottom` vertically (likewise horizontally).
    pub fn inset<P: Into<Padding>>(mut self, inset: P) -> Self {
        self.inset = inset.into();
        self
    }

    /// Use the complete layout box for paint, as CSS border-box does.
    /// Legacy vendored callers retain their reserved press clearance by default.
    pub fn border_box(mut self, enabled: bool) -> Self {
        self.border_box = enabled;
        self
    }

    pub(super) fn decoration(
        mut self,
        decoration: impl Fn(&Theme, Status) -> (bool, f32) + 'a,
    ) -> Self {
        self.decoration = Some(Box::new(decoration));
        self
    }

    fn clearance(&self) -> Padding {
        // A transparent inset can already provide the pixel of press travel.
        let travel: f32 = if self.translate && !self.border_box {
            1.0
        } else {
            0.0
        };
        Padding {
            top: travel.max(self.inset.top),
            bottom: travel.max(self.inset.bottom),
            ..self.inset
        }
    }

    /// Sets the message that will be produced when the [`Button`] is pressed.
    pub fn on_press(mut self, on_press: Message) -> Self {
        self.on_press = Some(OnPress::Direct(on_press));
        self
    }

    /// Sets the message that will be produced when the [`Button`] is pressed.
    ///
    /// This is analogous to [`Button::on_press`], but using a closure to produce
    /// the message.
    ///
    /// This closure will only be called when the [`Button`] is actually pressed and,
    /// therefore, this method is useful to reduce overhead if creating the resulting
    /// message is slow.
    pub fn on_press_with(mut self, on_press: impl Fn() -> Message + 'a) -> Self {
        self.on_press = Some(OnPress::Closure(Box::new(on_press)));
        self
    }

    /// Sets the message that will be produced when the [`Button`] is pressed,
    /// if `Some`.
    pub fn on_press_maybe(mut self, on_press: Option<Message>) -> Self {
        self.on_press = on_press.map(OnPress::Direct);
        self
    }

    /// Sets whether the [`Button`] is disabled. A disabled button ignores
    /// input, is not focusable and paints with [`Status::Disabled`].
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the message that should be produced when the [`Button`] gains
    /// focus.
    pub fn on_focus(mut self, on_focus: Message) -> Self {
        self.on_focus = Some(on_focus);
        self
    }

    /// Sets the message that should be produced when the [`Button`] loses
    /// focus.
    pub fn on_blur(mut self, on_blur: Message) -> Self {
        self.on_blur = Some(on_blur);
        self
    }

    /// Sets the [`widget::Id`] of the [`Button`].
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets whether the contents of the [`Button`] should be clipped on
    /// overflow.
    pub fn clip(mut self, clip: bool) -> Self {
        self.clip = clip;
        self
    }

    /// Whether hover colors interpolate over 150 ms. Defaults to `true`.
    pub fn animate_hover(mut self, animate: bool) -> Self {
        self.animate_hover = animate;
        self
    }

    /// Whether to translate the content down by 1px on press.
    ///
    /// Defaults to `true`. Set to `false` for non-button elements styled
    /// as buttons (e.g. sidebar menu items).
    #[must_use]
    pub fn translate(mut self, translate: bool) -> Self {
        self.translate = translate;
        self
    }

    /// Sets the [`mouse::Interaction`] to use when hovering the [`Button`].
    #[must_use]
    pub fn interaction(mut self, interaction: mouse::Interaction) -> Self {
        self.interaction = Some(interaction);
        self
    }

    /// Sets the style of the [`Button`].
    ///
    /// Accepts any value that converts into the button's [`StyleFn`] —
    /// typically a variant unit struct, a `Spec`, or `Box::new(closure)`
    /// for ad-hoc styles.
    #[must_use]
    pub fn style(mut self, style: impl Into<StyleFn<'a, Theme>>) -> Self
    where
        Theme::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.class = style.into().into();
        self
    }

    /// Sets the style class of the [`Button`].
    #[must_use]
    pub fn class(mut self, class: impl Into<Theme::Class<'a>>) -> Self {
        self.class = class.into();
        self
    }
}

#[derive(Debug, Clone)]
struct State {
    focus: focus::State,
    was_focused: bool,
    is_pressed: bool,
    hover: Animation<bool>,
    ring: Animation<bool>,
    frame: Instant,
    text: Vec<Rectangle>,
}

impl State {
    fn status(&self, disabled: bool, is_hovered: bool) -> Status {
        if disabled {
            Status::Disabled
        } else if is_hovered && self.is_pressed {
            Status::Pressed
        } else if self.focus.ring() {
            Status::Focused { is_hovered }
        } else if is_hovered {
            Status::Hovered
        } else {
            Status::Active
        }
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            focus: focus::State::default(),
            was_focused: false,
            is_pressed: false,
            frame: Instant::now(),
            text: Vec::new(),
            hover: transition(),
            ring: transition(),
        }
    }
}

/// Nova's 150 ms `transition-all`, for hover colors and the focus ring.
fn transition() -> Animation<bool> {
    Animation::new(false)
        .easing(Easing::Custom(|t| {
            crate::animation::cubic_bezier(0.4, 0.0, 0.2, 1.0, t)
        }))
        .duration(Duration::from_millis(150))
}

impl operation::Focusable for State {
    fn is_focused(&self) -> bool {
        self.focus.focused
    }

    fn focus(&mut self) {
        self.focus.focus();
    }

    fn unfocus(&mut self) {
        self.focus.unfocus();
        self.is_pressed = false;
    }
}

impl<'a, Message, Theme, Renderer> widget::Meta for Button<'a, Message, Theme, Renderer>
where
    Renderer: crate::core::Renderer,
    Theme: Catalog,
{
}

impl<'a, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Button<'a, Message, Theme, Renderer>
where
    Message: 'a + Clone,
    Renderer: 'a + crate::core::Renderer,
    Theme: Catalog,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_mut(&mut self.content));
        if self.disabled {
            let state = tree.state.downcast_mut::<State>();
            state.focus = focus::State::default();
            state.is_pressed = false;
        }

        let size = self.content.size();
        self.width = self.width.stack(size.width);
        self.height = self.height.stack(size.height);
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        let clearance = self.clearance();
        let padding = Padding {
            top: self.padding.top + clearance.top,
            bottom: self.padding.bottom + clearance.bottom,
            left: self.padding.left + clearance.left,
            right: self.padding.right + clearance.right,
        };
        layout::positioned(
            tree,
            limits,
            self.width,
            self.height,
            padding,
            |tree, limits| {
                // Measure intrinsic content before centering it in the resolved
                // button, including a width imposed by a parent grid.
                let mut child_limits = *limits;
                child_limits.min.height = 0.0;
                if self.border_box {
                    child_limits.min.width = 0.0;
                }
                self.content.layout(tree, renderer, &child_limits);

                tree.size
            },
            |content, available| {
                let x = if self.border_box {
                    (available.width - content.width) / 2.0
                } else {
                    0.0
                };
                Vector::new(
                    x,
                    (available.height - content.height) / 2.0 + self.inset.top - clearance.top,
                )
            },
        );
        let mut text = Vec::new();
        let local = Layout::new(tree.size);
        let (child_layout, child) = local
            .iter_mut(&mut tree.children)
            .next()
            .expect("Button content");
        self.content.operate(
            child,
            child_layout,
            &local.bounds(),
            renderer,
            &mut TextBounds(&mut text),
        );
        tree.state.downcast_mut::<State>().text = text;
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if !self.disabled {
            let state = tree.state.downcast_mut::<State>();
            operation.focusable(self.id.as_ref(), layout.bounds(), state);
            operation.custom(self.id.as_ref(), layout.bounds(), &mut state.focus);
        }

        operation.container(None, layout.bounds(), viewport);
        operation.traverse(&mut |operation| {
            let (child_layout, child_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

            self.content
                .operate(child_tree, child_layout, viewport, renderer, operation);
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
        let (child_layout, child_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content.update(
            child_tree,
            event,
            child_layout,
            cursor,
            renderer,
            shell,
            viewport,
        );

        if shell.is_event_captured() {
            // A sibling can claim this press before a previously focused button
            // sees it. The outside press must still clear that button's focus.
            let outside_press = matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerPressed { .. })
            ) && !cursor.is_over(layout.bounds());
            if !outside_press {
                return;
            }
        }

        // Detect focus changes from operations (e.g., Tab key)
        {
            let state = tree.state.downcast_mut::<State>();
            if state.focus.focused != state.was_focused {
                if state.focus.focused {
                    if let Some(on_focus) = &self.on_focus {
                        shell.publish(on_focus.clone());
                    }
                } else if let Some(on_blur) = &self.on_blur {
                    shell.publish(on_blur.clone());
                }
                state.was_focused = state.focus.focused;
            }
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let state = tree.state.downcast_mut::<State>();
                let bounds = layout.bounds();

                if cursor.is_over(bounds) {
                    if !self.disabled {
                        state.is_pressed = true;
                        state.focus.keyboard = false;
                        shell.capture_event();

                        if !state.focus.focused {
                            state.focus.focused = true;
                            state.was_focused = true;
                            if let Some(on_focus) = &self.on_focus {
                                shell.publish(on_focus.clone());
                            }
                        }
                    }
                } else if state.focus.focused {
                    state.focus.focused = false;
                    state.was_focused = false;
                    if let Some(on_blur) = &self.on_blur {
                        shell.publish(on_blur.clone());
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                let state = tree.state.downcast_mut::<State>();

                if !self.disabled && state.is_pressed {
                    state.is_pressed = false;

                    if cursor.is_over(layout.bounds())
                        && let Some(on_press) = &self.on_press
                    {
                        shell.publish(on_press.get());
                    }

                    shell.capture_event();
                }
            }
            Event::Window(window::Event::Unfocused) => {
                let state = tree.state.downcast_mut::<State>();
                state.is_pressed = false;
                state.focus.focused = false;
            }
            Event::Touch(touch::Event::FingerLost { .. }) => {
                let state = tree.state.downcast_mut::<State>();

                state.is_pressed = false;
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => {
                let state = tree.state.downcast_mut::<State>();

                if state.focus.focused && !self.disabled {
                    let _ = state.focus.key(key);
                    match key.as_ref() {
                        keyboard::Key::Named(key::Named::Enter)
                        | keyboard::Key::Named(key::Named::Space) => {
                            if let Some(on_press) = &self.on_press {
                                shell.publish(on_press.get());
                            }
                            shell.capture_event();
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        let state = tree.state.downcast_mut::<State>();
        let is_hovered = cursor.is_over(layout.bounds());

        // Animate hover transitions
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.frame = *now;
            let should_hover = is_hovered && !self.disabled;
            if should_hover != state.hover.value() {
                state.hover.go_mut(should_hover, *now);
            }
            if self.animate_hover && state.hover.is_animating(*now) {
                shell.request_redraw();
            }
            let ringed = state.focus.ring() && !self.disabled;
            if ringed != state.ring.value() {
                state.ring.go_mut(ringed, *now);
            }
            if state.ring.is_animating(*now) {
                shell.request_redraw();
            }
        }

        let current_status = state.status(self.disabled, is_hovered);

        if let Event::Window(window::Event::RedrawRequested(_now)) = event {
            self.status = Some(current_status);
        } else if self.status.is_some_and(|status| status != current_status) {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let (content_layout, content_tree) = layout.iter(&tree.children).next().unwrap();
        let state = tree.state.downcast_ref::<State>();

        let status = state.status(self.disabled, cursor.is_over(bounds));
        let now = state.frame;

        let hovering = self.animate_hover && state.hover.is_animating(now);
        let mut style = if status != Status::Disabled && hovering {
            // Keep a focused button's ring while its hover colors transition.
            let (active, hovered) = if matches!(status, Status::Focused { .. }) {
                (
                    theme.style(&self.class, Status::Focused { is_hovered: false }),
                    theme.style(&self.class, Status::Focused { is_hovered: true }),
                )
            } else {
                (
                    theme.style(&self.class, Status::Active),
                    theme.style(&self.class, Status::Hovered),
                )
            };

            fn bg_color(style: &Style) -> Option<Color> {
                style.background.as_ref().map(|b| match b {
                    Background::Color(c) => *c,
                    _ => Color::TRANSPARENT,
                })
            }

            let hovered_bg = bg_color(&hovered).unwrap_or(Color::TRANSPARENT);
            // For active bg: if None (transparent), use the hovered color with 0 alpha
            // so we interpolate the alpha channel cleanly without color shift
            let active_bg = bg_color(&active).unwrap_or(Color {
                a: 0.0,
                ..hovered_bg
            });

            let bg = state.hover.interpolate(active_bg, hovered_bg, now);
            let text = state
                .hover
                .interpolate(active.text_color, hovered.text_color, now);

            Style {
                background: Some(Background::Color(bg)),
                text_color: text,
                border: if state.hover.value() {
                    hovered.border
                } else {
                    active.border
                },
                shadow: if state.hover.value() {
                    hovered.shadow
                } else {
                    active.shadow
                },
                snap: active.snap,
                ring: active.ring,
            }
        } else {
            theme.style(&self.class, status)
        };

        // Nova's `transition-all` fades the ring in and out with the colors.
        if status != Status::Disabled && state.ring.is_animating(now) {
            let shown = state.ring.interpolate(0.0, 1.0, now);
            style.ring = theme
                .style(&self.class, Status::Focused { is_hovered: false })
                .ring
                .map(|mut ring| {
                    ring.color.a *= shown;
                    ring
                });
        }

        if let Some(join) = self.join {
            let before = style.border.radius;
            let after = join.radius(before);
            style.border.radius = after;
            if let Some(ring) = &mut style.ring {
                ring.radius.top_left += after.top_left - before.top_left;
                ring.radius.top_right += after.top_right - before.top_right;
                ring.radius.bottom_left += after.bottom_left - before.bottom_left;
                ring.radius.bottom_right += after.bottom_right - before.bottom_right;
            }
        }

        let (underline, ring_offset) = self
            .decoration
            .as_ref()
            .map(|f| f(theme, status))
            .unwrap_or_default();

        // Rhea/Nova active:translate-y-px moves paint inside the reserved clearance.
        let press_y = if self.translate && status == Status::Pressed {
            1.0
        } else {
            0.0
        };

        let visual_bounds = bounds.shrink(self.clearance());

        // Translate everything down by press_y
        renderer.with_translation(Vector::new(0.0, press_y), |renderer| {
            if let Some(ring) = style.ring
                && ring.width > 0.
            {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: visual_bounds.expand(ring.width + ring_offset),
                        border: ring,
                        snap: style.snap,
                        ..renderer::Quad::default()
                    },
                    Color::TRANSPARENT,
                );
            }
            let content = |renderer: &mut Renderer| {
                let viewport = if self.clip {
                    visual_bounds.intersection(viewport).unwrap_or(*viewport)
                } else {
                    *viewport
                };

                self.content.draw(
                    content_tree,
                    renderer,
                    theme,
                    &renderer::Style {
                        text_color: style.text_color,
                    },
                    content_layout,
                    cursor,
                    &viewport,
                );
                if underline {
                    for text in &state.text {
                        renderer.fill_quad(
                            renderer::Quad {
                                bounds: Rectangle {
                                    x: bounds.x + text.x,
                                    y: bounds.y + text.y + text.height - 1.0,
                                    width: text.width,
                                    height: 1.0,
                                },
                                ..renderer::Quad::default()
                            },
                            style.text_color,
                        );
                    }
                }
            };
            if style.background.is_some() || style.border.width > 0.0 || style.shadow.color.a > 0.0
            {
                join::paint(
                    renderer,
                    renderer::Quad {
                        bounds: visual_bounds,
                        border: style.border,
                        shadow: style.shadow,
                        snap: style.snap,
                    },
                    style
                        .background
                        .unwrap_or(Background::Color(Color::TRANSPARENT)),
                    self.join,
                    *viewport,
                    content,
                );
            } else {
                content(renderer);
            }
        });
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) && !self.disabled {
            self.interaction.clone().unwrap_or_default()
        } else {
            mouse::Interaction::default()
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
        let (child_layout, child_tree) = layout.iter_mut(&mut tree.children).next().unwrap();

        self.content.overlay(
            child_tree,
            child_layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}

impl<'a, Message, Theme, Renderer> From<Button<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Theme: Catalog + 'a,
    Renderer: crate::core::Renderer + 'a,
{
    fn from(button: Button<'a, Message, Theme, Renderer>) -> Self {
        button._boxed()
    }
}

/// The default [`Padding`] of a [`Button`].
pub const DEFAULT_PADDING: Padding = Padding {
    top: 5.0,
    bottom: 5.0,
    right: 10.0,
    left: 10.0,
};

/// The possible status of a [`Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// The [`Button`] can be pressed.
    Active,
    /// The [`Button`] can be pressed and it is being hovered.
    Hovered,
    /// The [`Button`] is being pressed.
    Pressed,
    /// The [`Button`] is focused via keyboard navigation.
    Focused {
        /// Whether the [`Button`] is hovered, while focused.
        is_hovered: bool,
    },
    /// The [`Button`] cannot be pressed.
    Disabled,
}

/// The style of a button.
///
/// If not specified with [`Button::style`]
/// the theme will provide the style.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// The [`Background`] of the button.
    pub background: Option<Background>,
    /// The text [`Color`] of the button.
    pub text_color: Color,
    /// The [`Border`] of the button.
    pub border: Border,
    /// An optional exterior stroke, with its radius measured at the outer edge.
    pub ring: Option<Border>,
    /// The [`Shadow`] of the button.
    pub shadow: Shadow,
    /// Whether the button should be snapped to the pixel grid.
    pub snap: bool,
}

impl Style {
    /// Updates the [`Style`] with the given [`Background`].
    pub fn with_background(self, background: impl Into<Background>) -> Self {
        Self {
            background: Some(background.into()),
            ..self
        }
    }
}

impl Default for Style {
    fn default() -> Self {
        Self {
            background: None,
            text_color: Color::BLACK,
            border: Border::default(),
            ring: None,
            shadow: Shadow::default(),
            snap: cfg!(feature = "crisp"),
        }
    }
}

struct TextBounds<'a>(&'a mut Vec<Rectangle>);
impl Operation for TextBounds<'_> {
    fn traverse(&mut self, visit: &mut dyn FnMut(&mut dyn Operation)) {
        visit(self);
    }
    fn text(&mut self, _: Option<&widget::Id>, bounds: Rectangle, _: &mut dyn operation::Text) {
        self.0.push(bounds);
    }
}

/// The theme catalog of a [`Button`].
///
/// All themes that can be used with [`Button`]
/// must implement this trait.
///
/// # Example
/// ```no_run
/// # use iced_widget::core::{Color, Background};
/// # use iced_widget::button::{Catalog, Status, Style};
/// # struct MyTheme;
/// #[derive(Debug, Default)]
/// pub enum ButtonClass {
///     #[default]
///     Primary,
///     Secondary,
///     Danger
/// }
///
/// impl Catalog for MyTheme {
///     type Class<'a> = ButtonClass;
///
///     fn default<'a>() -> Self::Class<'a> {
///         ButtonClass::default()
///     }
///
///     fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
///         let mut style = Style::default();
///
///         match class {
///             ButtonClass::Primary => {
///                 style.background = Some(Background::Color(Color::from_rgb(0.529, 0.808, 0.921)));
///             },
///             ButtonClass::Secondary => {
///                 style.background = Some(Background::Color(Color::WHITE));
///             },
///             ButtonClass::Danger => {
///                 style.background = Some(Background::Color(Color::from_rgb(0.941, 0.502, 0.502)));
///             },
///         }
///
///         style
///     }
/// }
/// ```
///
/// Although, in order to use [`Button::style`]
/// with `MyTheme`, [`Catalog::Class`] must implement
/// `From<StyleFn<'_, MyTheme>>`.
pub trait Catalog {
    /// The item class of the [`Catalog`].
    type Class<'a>;

    /// The default class produced by the [`Catalog`].
    fn default<'a>() -> Self::Class<'a>;

    /// The [`Style`] of a class with the given status.
    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style;
}

/// A styling function for a [`Button`].
pub type StyleFn<'a, Theme> = Box<dyn Fn(&Theme, Status) -> Style + 'a>;

impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(primary)
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        class(self, status)
    }
}

// --- Interop with `iced_widget::button` ---

impl From<iced_widget::button::Style> for Style {
    fn from(s: iced_widget::button::Style) -> Self {
        Self {
            background: s.background,
            text_color: s.text_color,
            border: s.border,
            ring: None,
            shadow: s.shadow,
            snap: s.snap,
        }
    }
}

impl From<Status> for iced_widget::button::Status {
    fn from(status: Status) -> Self {
        mod iced {
            pub use iced_widget::button::Status;
        }
        match status {
            Status::Active => iced::Status::Active,
            Status::Hovered => iced::Status::Hovered,
            Status::Pressed => iced::Status::Pressed,
            Status::Focused { is_hovered: true } => iced::Status::Hovered,
            Status::Focused { is_hovered: false } => iced::Status::Active,
            Status::Disabled => iced::Status::Disabled,
        }
    }
}

/// Wraps an [`iced_widget::button::StyleFn`] so it can be used as a
/// [`StyleFn`] for this button.
///
/// Our [`Status::Focused`] variant degrades to `Hovered` (if hovered) or
/// `Active` (if not) when calling the upstream style function.
pub fn from_iced_style<'a>(f: iced_widget::button::StyleFn<'a, Theme>) -> StyleFn<'a, Theme> {
    Box::new(move |theme, status| f(theme, status.into()).into())
}

/// A primary button; denoting a main action.
pub fn primary(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();
    let base = styled(palette.primary.base);

    match status {
        Status::Active | Status::Pressed => base,
        Status::Hovered => Style {
            background: Some(Background::Color(palette.primary.strong.color)),
            ..base
        },
        Status::Focused { is_hovered } => Style {
            border: Border {
                color: palette.primary.strong.color,
                width: 2.0,
                ..base.border
            },
            background: if is_hovered {
                Some(Background::Color(palette.primary.strong.color))
            } else {
                base.background
            },
            ..base
        },
        Status::Disabled => disabled(base),
    }
}

/// A secondary button; denoting a complementary action.
pub fn secondary(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();
    let base = styled(palette.secondary.base);

    match status {
        Status::Active | Status::Pressed => base,
        Status::Hovered => Style {
            background: Some(Background::Color(palette.secondary.strong.color)),
            ..base
        },
        Status::Focused { is_hovered } => Style {
            border: Border {
                color: palette.secondary.strong.color,
                width: 2.0,
                ..base.border
            },
            background: if is_hovered {
                Some(Background::Color(palette.secondary.strong.color))
            } else {
                base.background
            },
            ..base
        },
        Status::Disabled => disabled(base),
    }
}

/// A success button; denoting a good outcome.
pub fn success(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();
    let base = styled(palette.success.base);

    match status {
        Status::Active | Status::Pressed => base,
        Status::Hovered => Style {
            background: Some(Background::Color(palette.success.strong.color)),
            ..base
        },
        Status::Focused { is_hovered } => Style {
            border: Border {
                color: palette.success.strong.color,
                width: 2.0,
                ..base.border
            },
            background: if is_hovered {
                Some(Background::Color(palette.success.strong.color))
            } else {
                base.background
            },
            ..base
        },
        Status::Disabled => disabled(base),
    }
}

/// A warning button; denoting a risky action.
pub fn warning(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();
    let base = styled(palette.warning.base);

    match status {
        Status::Active | Status::Pressed => base,
        Status::Hovered => Style {
            background: Some(Background::Color(palette.warning.strong.color)),
            ..base
        },
        Status::Focused { is_hovered } => Style {
            border: Border {
                color: palette.warning.strong.color,
                width: 2.0,
                ..base.border
            },
            background: if is_hovered {
                Some(Background::Color(palette.warning.strong.color))
            } else {
                base.background
            },
            ..base
        },
        Status::Disabled => disabled(base),
    }
}

/// A danger button; denoting a destructive action.
pub fn danger(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();
    let base = styled(palette.danger.base);

    match status {
        Status::Active | Status::Pressed => base,
        Status::Hovered => Style {
            background: Some(Background::Color(palette.danger.strong.color)),
            ..base
        },
        Status::Focused { is_hovered } => Style {
            border: Border {
                color: palette.danger.strong.color,
                width: 2.0,
                ..base.border
            },
            background: if is_hovered {
                Some(Background::Color(palette.danger.strong.color))
            } else {
                base.background
            },
            ..base
        },
        Status::Disabled => disabled(base),
    }
}

/// A text button; useful for links.
pub fn text(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();

    let base = Style {
        text_color: palette.background.base.text,
        ..Style::default()
    };

    match status {
        Status::Active | Status::Pressed => base,
        Status::Hovered => Style {
            text_color: palette.background.base.text.scale_alpha(0.8),
            ..base
        },
        Status::Focused { is_hovered } => Style {
            border: Border {
                color: palette.primary.strong.color,
                width: 2.0,
                ..base.border
            },
            text_color: if is_hovered {
                palette.background.base.text.scale_alpha(0.8)
            } else {
                base.text_color
            },
            ..base
        },
        Status::Disabled => disabled(base),
    }
}

/// A button using background shades.
pub fn background(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();
    let base = styled(palette.background.base);

    match status {
        Status::Active => base,
        Status::Pressed => Style {
            background: Some(Background::Color(palette.background.strong.color)),
            ..base
        },
        Status::Hovered => Style {
            background: Some(Background::Color(palette.background.weak.color)),
            ..base
        },
        Status::Focused { is_hovered } => Style {
            border: Border {
                color: palette.primary.strong.color,
                width: 2.0,
                ..base.border
            },
            background: if is_hovered {
                Some(Background::Color(palette.background.weak.color))
            } else {
                base.background
            },
            ..base
        },
        Status::Disabled => disabled(base),
    }
}

/// A subtle button using weak background shades.
pub fn subtle(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();
    let base = styled(palette.background.weakest);

    match status {
        Status::Active => base,
        Status::Pressed => Style {
            background: Some(Background::Color(palette.background.strong.color)),
            ..base
        },
        Status::Hovered => Style {
            background: Some(Background::Color(palette.background.weaker.color)),
            ..base
        },
        Status::Focused { is_hovered } => Style {
            border: Border {
                color: palette.primary.strong.color,
                width: 2.0,
                ..base.border
            },
            background: if is_hovered {
                Some(Background::Color(palette.background.weaker.color))
            } else {
                base.background
            },
            ..base
        },
        Status::Disabled => disabled(base),
    }
}

fn styled(pair: palette::Pair) -> Style {
    Style {
        background: Some(Background::Color(pair.color)),
        text_color: pair.text,
        border: border::rounded(2),
        ..Style::default()
    }
}

fn disabled(style: Style) -> Style {
    Style {
        background: style
            .background
            .map(|background| background.scale_alpha(0.5)),
        text_color: style.text_color.scale_alpha(0.5),
        ..style
    }
}

type Decoration<'a, Theme> = Box<dyn Fn(&Theme, Status) -> (bool, f32) + 'a>;
