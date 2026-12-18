//! Togglers (switches) let users make binary choices by toggling a switch.
//!
//! This is a sweetened version of `iced`'s [`toggler`], vendored from
//! sweeten with two additions on top of sweeten's animated thumb slide:
//!
//! - **Focus ring painter** in `draw()` — when `Style::ring` is `Some`, a
//!   colored halo is rendered behind the track bounds. Stock iced's
//!   `toggler::Style` has no ring field; we add it here so our nova-correct
//!   focus-visible halo (`focus-visible:ring-3 ring-ring/50`) renders.
//! - **Local `Style` / `Catalog` / `StyleFn`** with the `ring` field,
//!   plus a lossless `From<iced_widget::toggler::Style>` so the Catalog
//!   impl on `iced_core::Theme` (sweeten's stock fallback) keeps working.
//!
//! [`toggler`]: https://docs.iced.rs/iced/widget/toggler/
use crate::core::alignment;
use crate::core::animation::Easing;
use crate::core::border;
use crate::core::font;
use crate::core::keyboard::{self, Key, key::Named};
use crate::core::layout;
use crate::core::mouse;
use crate::core::renderer;
use crate::core::text;
use crate::core::text::mark;
use crate::core::text::paragraph;
use crate::core::time::Instant;
use crate::core::touch;
use crate::core::widget;
use crate::core::widget::operation::Focusable;
use crate::core::widget::tree::{self, Tree};
use crate::core::window;
use crate::core::{
    Animation, Background, Border, Color, Element, Em, Event, Font, Layout, Length, Pixels,
    Rectangle, Shell, Size, Theme, Widget,
};
use crate::operation::control::Control;
use crate::operation::focus;

use std::marker::PhantomData;

// Iced's widget crate re-exports `core::widget::text::*` at `crate::text`. We
// can't reuse that path (our `crate::text` is the icedcn typography helpers,
// and `use iced_widget::text` collides with `crate::core::text` already in
// scope above). A private re-exporting module gives the vendored draw + layout
// calls shallow `text_helpers::*` paths that satisfy the pre-commit deep-path
// / aliased-import checks. Mirrors `widget/src/checkbox/widget.rs`.
mod text_helpers {
    pub use iced_widget::text::{Format, Style, draw, draw_marks, layout};
}

/// A toggler (switch) widget.
pub struct Toggler<'a, Message, Theme = iced_widget::Theme, Renderer = iced_widget::Renderer>
where
    Theme: Catalog,
    Renderer: text::Renderer,
{
    is_toggled: bool,
    is_controlled: bool,
    is_disabled: bool,
    pub(super) disabled_opacity: Option<(f32, SupportsOpacity<Renderer>)>,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    label: Option<text::Fragment<'a>>,
    width: Length,
    size: f32,
    track_width: f32,
    text_size: Option<Pixels>,
    line_height: text::LineHeight,
    alignment: text::Alignment,
    text_shaping: text::Shaping,
    wrapping: text::Wrapping,
    letter_spacing: Em,
    font_features: Vec<font::Feature>,
    spacing: f32,
    font: Option<Font>,
    class: Theme::Class<'a>,
    interaction: Option<mouse::Interaction>,
    last_status: Option<Status>,
    renderer: PhantomData<Renderer>,
}

type SupportsOpacity<Renderer> = fn(&Renderer) -> bool;

impl<'a, Message, Theme, Renderer> Toggler<'a, Message, Theme, Renderer>
where
    Theme: Catalog,
    Renderer: text::Renderer,
{
    /// The default size of a [`Toggler`].
    ///
    /// `DEFAULT_SIZE` represents the **track height** in pixels. Nova default:
    /// `data-[size=default]:h-[18.4px]`. The track **width** is derived as
    /// `32.0 / 18.4 * size` so the 32 × 18.4 aspect ratio is preserved at
    /// any caller-supplied size. The thumb diameter is
    /// `size - 2 * (padding_ratio * size) ≈ 16 px` at the default size,
    /// matching `group-data-[size=default]/switch:size-4` (16 × 16 px).
    ///
    /// Sweeten uses 16; we use 18.4 to match the nova spec exactly.
    pub const DEFAULT_SIZE: f32 = 18.4;

    /// Creates a new controlled [`Toggler`] showing `is_toggled`.
    pub fn new(is_toggled: bool) -> Self {
        Toggler {
            is_toggled,
            is_controlled: true,
            is_disabled: false,
            disabled_opacity: None,
            on_toggle: None,
            label: None,
            width: Length::Shrink,
            size: Self::DEFAULT_SIZE,
            track_width: 32.,
            text_size: None,
            line_height: text::LineHeight::default(),
            alignment: text::Alignment::Default,
            text_shaping: text::Shaping::default(),
            wrapping: text::Wrapping::default(),
            letter_spacing: Em::default(),
            font_features: Vec::new(),
            // Nova's demo uses `space-x-2` = 8 px between the switch and its
            // inline label. Fix at 8 px regardless of size so it doesn't
            // drift when callers pass a custom size.
            spacing: 8.0,
            font: None,
            class: Theme::default(),
            interaction: None,
            last_status: None,
            renderer: PhantomData,
        }
    }

    /// Sets the label of the [`Toggler`].
    pub fn label(mut self, label: impl text::IntoFragment<'a>) -> Self {
        self.label = Some(label.into_fragment());
        self
    }

    /// Makes the [`Toggler`] uncontrolled: it starts at `is_toggled` and
    /// keeps its own value in the widget tree from then on.
    pub fn uncontrolled(mut self, is_toggled: bool) -> Self {
        self.is_toggled = is_toggled;
        self.is_controlled = false;
        self
    }

    /// Sets whether the [`Toggler`] is disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Sets the message that should be produced when a user toggles
    /// the [`Toggler`].
    pub fn on_toggle(mut self, on_toggle: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_toggle = Some(Box::new(on_toggle));
        self
    }

    /// Sets the message that should be produced when a user toggles
    /// the [`Toggler`], if `Some`.
    pub fn on_toggle_maybe(mut self, on_toggle: Option<impl Fn(bool) -> Message + 'a>) -> Self {
        self.on_toggle = on_toggle.map(|on_toggle| Box::new(on_toggle) as _);
        self
    }

    /// Sets the size of the [`Toggler`].
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        let height = size.into().0;
        self.track_width = height * 32. / Self::DEFAULT_SIZE;
        self.size = height;
        self
    }

    pub(super) fn track_size(mut self, width: f32, height: f32) -> Self {
        self.track_width = width;
        self.size = height;
        self
    }

    /// Sets the width of the [`Toggler`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the text size of the [`Toggler`].
    pub fn text_size(mut self, text_size: impl Into<Pixels>) -> Self {
        self.text_size = Some(text_size.into());
        self
    }

    /// Sets the text [`text::LineHeight`] of the [`Toggler`].
    pub fn line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
        self.line_height = line_height.into();
        self
    }

    /// Sets the horizontal alignment of the text of the [`Toggler`]
    pub fn alignment(mut self, alignment: impl Into<text::Alignment>) -> Self {
        self.alignment = alignment.into();
        self
    }

    /// Sets the [`text::Shaping`] strategy of the [`Toggler`].
    pub fn shaping(mut self, shaping: text::Shaping) -> Self {
        self.text_shaping = shaping;
        self
    }

    /// Sets the [`text::Wrapping`] strategy of the [`Toggler`].
    pub fn wrapping(mut self, wrapping: text::Wrapping) -> Self {
        self.wrapping = wrapping;
        self
    }

    /// Sets the letter spacing of the [`Toggler`].
    pub fn letter_spacing(mut self, letter_spacing: impl Into<Em>) -> Self {
        self.letter_spacing = letter_spacing.into();
        self
    }

    /// Adds a single font feature to the [`Toggler`].
    pub fn font_feature(mut self, feature: impl Into<font::Feature>) -> Self {
        self.font_features.push(feature.into());
        self
    }

    /// Sets the font features of the [`Toggler`].
    pub fn font_features(mut self, features: Vec<font::Feature>) -> Self {
        self.font_features = features;
        self
    }

    /// Sets the spacing between the [`Toggler`] and the text.
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        self.spacing = spacing.into().0;
        self
    }

    /// Sets the [`Font`] of the text of the [`Toggler`].
    pub fn font(mut self, font: impl Into<Font>) -> Self {
        self.font = Some(font.into());
        self
    }

    /// Sets the [`mouse::Interaction`] to use when the cursor is over the
    /// [`Toggler`].
    #[must_use]
    pub fn interaction(mut self, interaction: mouse::Interaction) -> Self {
        self.interaction = Some(interaction);
        self
    }

    /// Sets the style of the [`Toggler`].
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self
    where
        Theme::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.class = (Box::new(style) as StyleFn<'a, Theme>).into();
        self
    }

    /// Sets the style class of the [`Toggler`].
    /// **Deviation from upstream sweeten**: stock sweeten gates `class` behind
    /// the `advanced` feature flag. We always expose it because our
    /// `.style(...)` bridge in `widget/src/switch.rs` needs to land a
    /// pre-baked `widget::StyleFn` (the closure that runs `from_core` on the
    /// core StyleFn's output). Without `class`, that bridge has nowhere to
    /// land. Mirrors the same deviation in `widget/src/checkbox/widget.rs`.
    #[must_use]
    pub fn class(mut self, class: impl Into<Theme::Class<'a>>) -> Self {
        self.class = class.into();
        self
    }
}

#[derive(Copy, Clone, PartialEq)]
enum Pointer {
    Mouse,
    Touch(touch::Finger),
}

/// Internal state for the animated [`Toggler`].
struct State<P: text::Paragraph> {
    paragraph: paragraph::Plain<P>,
    /// The value an uncontrolled toggler keeps across rebuilds; a
    /// controlled one mirrors its prop here.
    value: bool,
    control: Control,
    animation: Animation<bool>,
    now: Option<Instant>,
    last_is_toggled: bool,
    focus: focus::State,
    key_down: Option<Named>,
    pointer_down: Option<Pointer>,
    ring: focus::Ring,
}

impl<P: text::Paragraph> Focusable for State<P> {
    fn is_focused(&self) -> bool {
        self.focus.focused
    }
    fn focus(&mut self) {
        self.focus.focus();
    }
    fn unfocus(&mut self) {
        self.focus.unfocus();
        self.key_down = None;
        self.pointer_down = None;
    }
}

impl<Message, Theme, Renderer> Toggler<'_, Message, Theme, Renderer>
where
    Theme: Catalog,
    Renderer: text::Renderer,
{
    /// Flip the toggler as a click does: an uncontrolled toggler stores the
    /// new value, and the change message is published either way.
    fn toggle(&mut self, state: &mut State<Renderer::Paragraph>, shell: &mut Shell<'_, Message>) {
        let next = !self.is_toggled;

        if !self.is_controlled {
            self.is_toggled = next;
            state.value = next;
            shell.request_redraw();
        }

        if let Some(on_toggle) = &self.on_toggle {
            shell.publish(on_toggle(next));
        }

        shell.capture_event();
    }
}

impl<Message, Theme, Renderer> widget::Meta for Toggler<'_, Message, Theme, Renderer>
where
    Theme: Catalog,
    Renderer: text::Renderer,
{
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Toggler<'_, Message, Theme, Renderer>
where
    Theme: Catalog,
    Renderer: text::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph> {
            paragraph: paragraph::Plain::default(),
            value: self.is_toggled,
            control: Control::new(self.is_toggled),
            animation: Animation::new(self.is_toggled)
                .very_quick()
                .easing(Easing::EaseOut),
            now: None,
            last_is_toggled: self.is_toggled,
            focus: focus::State::default(),
            key_down: None,
            pointer_down: None,
            ring: focus::Ring::default(),
        })
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: Length::Shrink,
        }
    }

    fn diff(&mut self, tree: &mut Tree) {
        // The children of the tree are the track and the label; they only
        // carry their geometry, so no state is needed.
        tree.children.resize_with(2, Tree::empty);

        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();

        if self.is_controlled {
            state.value = self.is_toggled;
        } else {
            self.is_toggled = state.value;
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        _viewport: &Rectangle,
        _renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();

        if !self.is_disabled {
            operation.focusable(None, layout.bounds(), state);
            operation.custom(None, layout.bounds(), &mut state.focus);
        }
        state.ring.visible = state.focus.ring() && !self.is_disabled;
        state.ring.disabled = self.is_disabled;
        operation.custom(None, layout.bounds(), &mut state.ring);
        state.control.set_checked(self.is_toggled);
        operation.custom(None, layout.bounds(), &mut state.control);
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        let limits = limits.width(self.width);

        let spacing = if self.label.is_some() {
            self.spacing
        } else {
            0.0
        };

        let toggler = {
            let size = if renderer::CRISP {
                let scale_factor = renderer.hint_factor().unwrap_or(1.0);

                (self.size * scale_factor).round() / scale_factor
            } else {
                self.size
            };

            Size::new(self.track_width, size)
        };

        let label = if let Some(label) = self.label.as_deref() {
            let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();

            text_helpers::layout(
                &mut state.paragraph,
                renderer,
                &limits.shrink(Size::new(toggler.width + spacing, 0.0)),
                label,
                text_helpers::Format {
                    width: self.width,
                    height: Length::Shrink,
                    line_height: Some(self.line_height),
                    size: self.text_size,
                    font: self.font,
                    align_x: self.alignment,
                    align_y: alignment::Vertical::Top,
                    shaping: self.text_shaping,
                    wrapping: self.wrapping,
                    ellipsis: text::Ellipsis::None,
                    letter_spacing: self.letter_spacing,
                    font_features: self.font_features.clone(),
                    font_variations: Vec::new(),
                    weight: None,
                },
            )
        } else {
            Size::ZERO
        };

        layout::next_to_each_other(tree, toggler, label, spacing);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();

        // A linked label (Field) pressed this toggler through the `activate`
        // operation; act on it like a click.
        if state.control.take_activation() && !self.is_disabled {
            state.focus.press();
            self.toggle(state, shell);
        }

        // Animation bookkeeping — runs regardless of whether the widget is
        // enabled, so that in-flight animations complete even if the toggler
        // becomes disabled.
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.now = Some(*now);

            if state.animation.is_animating(*now) {
                shell.request_redraw();
            }
        }

        if self.is_toggled != state.last_is_toggled {
            state.last_is_toggled = self.is_toggled;

            let now = match event {
                Event::Window(window::Event::RedrawRequested(now)) => *now,
                _ => Instant::now(),
            };
            state.now = Some(now);
            state.animation.go_mut(self.is_toggled, now);
            shell.request_redraw();
        }

        let target = layout.bounds().expand([8., 12.]);
        let (pointer, hit) = match event {
            Event::Touch(
                touch::Event::FingerPressed { id, position, .. }
                | touch::Event::FingerLifted { id, position, .. }
                | touch::Event::FingerLost { id, position, .. },
            ) => (
                Pointer::Touch(*id),
                target.contains(*position) && viewport.contains(*position),
            ),
            _ => (
                Pointer::Mouse,
                cursor.is_over(target) && cursor.is_over(*viewport),
            ),
        };
        let previous = state.focus;
        if self.is_disabled {
            state.unfocus();
        } else {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. }) => {
                    if state.pointer_down.is_some() {
                        return;
                    }
                    state.focus.focused = hit && !shell.is_event_captured();
                    state.pointer_down = state.focus.focused.then_some(pointer);
                    state.focus.keyboard = false;
                    state.key_down = None;
                    if state.pointer_down.is_some() {
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. }) => {
                    if state.pointer_down == Some(pointer) {
                        state.pointer_down = None;
                        if hit && !shell.is_event_captured() {
                            self.toggle(state, shell);
                        }
                        shell.capture_event();
                    }
                }
                Event::Touch(touch::Event::FingerLost { .. })
                    if state.pointer_down == Some(pointer) =>
                {
                    state.pointer_down = None
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(key @ (Named::Space | Named::Enter)),
                    ..
                }) if state.focus.focused && !shell.is_event_captured() => {
                    state.focus.keyboard = true;
                    state.key_down = Some(*key);
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyReleased {
                    key: Key::Named(key),
                    ..
                }) if state.key_down == Some(*key) => {
                    state.key_down = None;
                    if state.focus.focused && !shell.is_event_captured() {
                        self.toggle(state, shell);
                    }
                }
                Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => {
                    let _ = state.focus.key(key);
                }
                Event::Window(window::Event::Unfocused) => state.unfocus(),
                _ => {}
            }
        }
        if previous != state.focus {
            shell.request_redraw();
        }

        let current_status = if self.is_disabled {
            Status::Disabled {
                is_toggled: self.is_toggled,
            }
        } else if cursor.is_over(layout.bounds()) {
            Status::Hovered {
                is_toggled: self.is_toggled,
            }
        } else {
            Status::Active {
                is_toggled: self.is_toggled,
            }
        };

        if let Event::Window(window::Event::RedrawRequested(_now)) = event {
            self.last_status = Some(current_status);
        } else if self
            .last_status
            .is_some_and(|status| status != current_status)
        {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            if self.is_disabled {
                mouse::Interaction::NotAllowed
            } else {
                self.interaction.clone().unwrap_or_default()
            }
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        defaults: &renderer::Style,
        layout: Layout,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State<Renderer::Paragraph>>();

        let mut children = layout.iter(&tree.children);
        let (toggler_layout, _) = children.next().unwrap();

        let current_status = self.last_status.unwrap_or(Status::Disabled {
            is_toggled: self.is_toggled,
        });
        let opacity = self.disabled_opacity.and_then(|(alpha, supports_opacity)| {
            (self.is_disabled && supports_opacity(renderer)).then_some(alpha)
        });
        let track_status = if opacity.is_some() {
            Status::Active {
                is_toggled: self.is_toggled,
            }
        } else {
            current_status
        };

        // While the toggle is animating, interpolate the fill colors between
        // the off- and on-state styles so the background/foreground fade in
        // sync with the handle slide, not snap instantly when `is_toggled`
        // flips.
        let style = match state.now {
            Some(now) if state.animation.is_animating(now) => {
                let off = theme.style(&self.class, track_status.with_toggled(false));
                let on = theme.style(&self.class, track_status.with_toggled(true));

                // Only `Background::Color` is interpolable here; fall back to
                // transparent for gradients so the draw code stays simple.
                let bg_color = |bg: &Background| match bg {
                    Background::Color(c) => *c,
                    Background::Gradient(_) => Color::TRANSPARENT,
                };

                let background = Background::Color(state.animation.interpolate(
                    bg_color(&off.background),
                    bg_color(&on.background),
                    now,
                ));
                let foreground = Background::Color(state.animation.interpolate(
                    bg_color(&off.foreground),
                    bg_color(&on.foreground),
                    now,
                ));

                // Snap non-color fields to the animation's current target —
                // interpolating border widths/radius/padding shimmers.
                let target = if state.animation.value() { on } else { off };
                Style {
                    background,
                    foreground,
                    ..target
                }
            }
            _ => theme.style(&self.class, track_status),
        };

        let style = if state.focus.ring() && !self.is_disabled && !state.ring.delegated {
            theme.focused(style)
        } else {
            style
        };

        if self.label.is_some() {
            let (label_layout, _) = children.next().unwrap();

            text_helpers::draw_marks(
                renderer,
                label_layout.bounds(),
                state.paragraph.raw(),
                theme.marks(),
            );

            text_helpers::draw(
                renderer,
                defaults,
                label_layout.bounds(),
                state.paragraph.raw(),
                text_helpers::Style {
                    color: if opacity.is_some() {
                        theme.style(&self.class, current_status).text_color
                    } else {
                        style.text_color
                    },
                    selection: None,
                },
                theme.selection(),
                viewport,
            );
        }

        let scale_factor = if renderer::CRISP {
            renderer.hint_factor().unwrap_or(1.0)
        } else {
            1.
        };
        let bounds = toggler_layout.bounds();
        if let Some(alpha) = opacity {
            renderer.start_opacity(
                bounds.expand(style.ring.map_or(0., |ring| ring.width)),
                alpha,
            );
        }

        let border_radius = style
            .border_radius
            .unwrap_or_else(|| border::Radius::new(bounds.height / 2.0));

        // Ring: paint a halo *outside* the track bounds, behind the main
        // fill, when `style.ring` is `Some`. Mirrors the text_input + checkbox
        // painters (`widget/src/text_input/widget.rs` lines 503-516,
        // `widget/src/checkbox/widget.rs` ring block in `draw`).
        // `border.width = ring.width` paints inward from the expanded
        // bounds, so the visible halo wraps around the track.
        if let Some(ring) = style.ring {
            let r = ring.width;
            let mut radius = border_radius;
            radius.top_left += r;
            radius.top_right += r;
            radius.bottom_right += r;
            radius.bottom_left += r;
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle {
                        x: bounds.x - r,
                        y: bounds.y - r,
                        width: bounds.width + r * 2.0,
                        height: bounds.height + r * 2.0,
                    },
                    border: Border {
                        radius,
                        width: r,
                        color: ring.color,
                    },
                    ..renderer::Quad::default()
                },
                Background::Color(Color::TRANSPARENT),
            );
        }

        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    radius: border_radius,
                    width: style.background_border_width,
                    color: style.background_border_color,
                },
                ..renderer::Quad::default()
            },
            style.background,
        );

        let toggle_bounds = {
            // Try to align toggle to the pixel grid
            let bounds = if renderer::CRISP {
                (bounds * scale_factor).round()
            } else {
                bounds
            };

            let padding = (style.padding_ratio * bounds.height).round();

            let left = padding;
            let right = bounds.width - bounds.height + padding;

            let x = match state.now {
                Some(now) => state.animation.interpolate(left, right, now),
                None => {
                    if self.is_toggled {
                        right
                    } else {
                        left
                    }
                }
            };

            Rectangle {
                x: bounds.x + x,
                y: bounds.y + padding,
                width: bounds.height - (2.0 * padding),
                height: bounds.height - (2.0 * padding),
            } * (1.0 / scale_factor)
        };

        renderer.fill_quad(
            renderer::Quad {
                bounds: toggle_bounds,
                border: Border {
                    radius: border_radius,
                    width: style.foreground_border_width,
                    color: style.foreground_border_color,
                },
                ..renderer::Quad::default()
            },
            style.foreground,
        );
        if opacity.is_some() {
            renderer.end_opacity();
        }
    }
}

impl<'a, Message, Theme, Renderer> From<Toggler<'a, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: Catalog + 'a,
    Renderer: text::Renderer + 'a,
{
    fn from(
        toggler: Toggler<'a, Message, Theme, Renderer>,
    ) -> Element<'a, Message, Theme, Renderer> {
        toggler._boxed()
    }
}

/// The possible status of a [`Toggler`].
///
/// **Deviation from upstream iced**: `Status` is re-exported from
/// `icedcn_core` so the whole crate (theme + widget + wrapper) speaks one
/// canonical type. Variants match upstream 1:1 so the rest of this file's
/// pattern matches keep working.
pub use icedcn_core::theme::switch::Status;

trait StatusExt {
    fn with_toggled(self, is_toggled: bool) -> Self;
}

impl StatusExt for Status {
    fn with_toggled(self, is_toggled: bool) -> Self {
        match self {
            Status::Active { .. } => Status::Active { is_toggled },
            Status::Hovered { .. } => Status::Hovered { is_toggled },
            Status::Disabled { .. } => Status::Disabled { is_toggled },
        }
    }
}

/// A ring of `width` pixels painted behind the switch track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    /// Halo color (already alpha-resolved by the catalog).
    pub color: Color,
    /// Halo thickness in pixels.
    pub width: f32,
}

/// The appearance of a toggler.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// The background [`Color`] of the toggler.
    pub background: Background,
    /// The width of the background border of the toggler.
    pub background_border_width: f32,
    /// The [`Color`] of the background border of the toggler.
    pub background_border_color: Color,
    /// The foreground [`Color`] of the toggler.
    pub foreground: Background,
    /// The width of the foreground border of the toggler.
    pub foreground_border_width: f32,
    /// The [`Color`] of the foreground border of the toggler.
    pub foreground_border_color: Color,
    /// The text [`Color`] of the toggler.
    pub text_color: Option<Color>,
    /// The border radius of the toggler.
    ///
    /// If `None`, the toggler will be perfectly round.
    pub border_radius: Option<border::Radius>,
    /// The ratio of separation between the background and the toggle in
    /// relative height.
    pub padding_ratio: f32,
    /// Optional ring painted around the switch.
    pub ring: Option<Ring>,
}

/// The theme catalog of a [`Toggler`].
pub trait Catalog: Sized {
    /// The item class of the [`Catalog`].
    type Class<'a>;

    /// The default class produced by the [`Catalog`].
    fn default<'a>() -> Self::Class<'a>;

    /// The [`Style`] of a class with the given status.
    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style;

    /// The global selection [`Color`].
    fn focused(&self, mut style: Style) -> Style {
        if style.ring.is_none() {
            let color = self.selection();
            style.background_border_color = color;
            style.ring = Some(Ring {
                color: color.scale_alpha(0.5),
                width: 3.,
            });
        }
        style
    }

    fn selection(&self) -> Color;

    /// The colors of marked text, as a find bar marks its matches.
    fn marks(&self) -> mark::Style {
        mark::Style::default()
    }
}

/// A styling function for a [`Toggler`].
///
/// This is just a boxed closure: `Fn(&Theme, Status) -> Style`.
pub type StyleFn<'a, Theme> = Box<dyn Fn(&Theme, Status) -> Style + 'a>;

/// Convert from iced's stock `toggler::Style` into the vendored widget's
/// `Style`. Lossless in this direction (iced has no `ring` field, so we set
/// `ring: None`). Used by `Catalog for iced_widget::Theme` to satisfy callers
/// that pick stock iced::Theme instead of `icedcn_core::Theme`.
impl From<iced_widget::toggler::Style> for Style {
    fn from(s: iced_widget::toggler::Style) -> Self {
        Style {
            background: s.background,
            background_border_width: s.background_border_width,
            background_border_color: s.background_border_color,
            foreground: s.foreground,
            foreground_border_width: s.foreground_border_width,
            foreground_border_color: s.foreground_border_color,
            text_color: s.text_color,
            border_radius: s.border_radius,
            padding_ratio: s.padding_ratio,
            ring: None,
        }
    }
}

/// Stock-iced fallback Catalog impl — for callers who pick
/// `iced_core::Theme` instead of `icedcn_core::Theme`. Routes through
/// iced's stock toggler default and lifts the result through
/// `From<iced_widget::toggler::Style> for Style`. Ring stays `None`.
impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(default)
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        class(self, status)
    }

    fn selection(&self) -> Color {
        <Theme as iced_widget::toggler::Catalog>::selection(self)
    }

    fn marks(&self) -> mark::Style {
        <Theme as iced_widget::toggler::Catalog>::marks(self)
    }
}

/// The default style of a stock-iced themed toggler. Lifts through iced's
/// own default toggler resolver and converts to our `Style`.
pub fn default(theme: &Theme, status: Status) -> Style {
    let iced: iced_widget::toggler::Style = <Theme as iced_widget::toggler::Catalog>::style(
        theme,
        &<Theme as iced_widget::toggler::Catalog>::default(),
        status,
    );
    iced.into()
}
