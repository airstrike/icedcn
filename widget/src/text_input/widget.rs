//! Text inputs display fields that can be filled with text.
//!
//! This is a sweetened version of `iced`'s [`text_input`] with additional
//! methods:
//!
//! - [`TextInput::on_focus`] — Emit a message when the input gains focus
//! - [`TextInput::on_blur`] — Emit a message when the input loses focus
//!
//! [`text_input`]: https://docs.iced.rs/iced/widget/text_input/
//!
//! # Example
//! ```ignore
//! // FIXME(phase-2.5/step-4): replace with a real `no_run` example once
//! // the `text_input(...)` helper lives in `widget/src/text_input.rs`.
//! # pub type Element<'a, Message> = iced_core::Element<'a, Message, iced_widget::Theme, iced_widget::Renderer>;
//! #
//! use icedcn_widget::text_input;
//!
//! #[derive(Debug, Clone)]
//! enum Message {
//!     ContentChanged(String),
//!     Focused,
//!     Blurred,
//! }
//!
//! fn view(state: &str) -> Element<'_, Message> {
//!     text_input("Type something...", state)
//!         .on_input(Message::ContentChanged)
//!         .on_focus(Message::Focused)
//!         .on_blur(Message::Blurred)
//!         .boxed()
//! }
//! ```
use super::caret::Caret;
use super::cursor::{self, Cursor};
use super::editor::Editor;
use super::history::{self, History};
use super::value::Value;
use crate::button::group::{Join, join};
use crate::edit::{self, Command, Intent, Motion, Platform, kill};
use crate::input_otp::Slots;
use crate::operation::focus;

use crate::core::Animation;
use std::marker::PhantomData;

use crate::core::alignment;
use crate::core::animation::Easing;
use crate::core::border::Radius;
use crate::core::clipboard;
use crate::core::font::Feature;
use crate::core::input_method;
use crate::core::keyboard;
use crate::core::keyboard::key;
use crate::core::layout;
use crate::core::mouse::{self, click};
use crate::core::renderer;
use crate::core::shell;
use crate::core::text::paragraph::{self, Paragraph as _};
use crate::core::text::{self, Text};
use crate::core::time::{Duration, Instant};
use crate::core::touch;
use crate::core::widget;
use crate::core::widget::operation::{self, Operation};
use crate::core::widget::tree::{self, Tree};
use crate::core::window;
use crate::core::{
    Alignment, Background, Border, Color, Event, Font, InputMethod, Layout, Length, LetterSpacing,
    Padding, Pixels, Point, Rectangle, Shell, Size, Theme, Vector, Widget, overlay,
};

/// A field that can be filled with text.
///
/// # Example
/// ```no_run
/// # mod iced { pub mod widget { pub use iced_widget::*; } pub use iced_widget::Renderer; pub use iced_widget::core::*; }
/// # use iced_widget::Widget;
/// # pub type Element<'a, Message> = iced_widget::core::Element<'a, Message, iced_widget::Theme, iced_widget::Renderer>;
/// #
/// use iced::widget::text_input;
///
/// struct State {
///    content: String,
/// }
///
/// #[derive(Debug, Clone)]
/// enum Message {
///     ContentChanged(String)
/// }
///
/// fn view(state: &State) -> Element<'_, Message> {
///     text_input("Type something here...", &state.content)
///         .on_input(Message::ContentChanged)
///         .boxed()
/// }
///
/// fn update(state: &mut State, message: Message) {
///     match message {
///         Message::ContentChanged(content) => {
///             state.content = content;
///         }
///     }
/// }
/// ```
pub struct TextInput<'a, Message, Theme = iced_widget::Theme, Renderer = iced_widget::Renderer>
where
    Theme: Catalog,
    Renderer: text::Renderer,
    Renderer::Paragraph: Caret,
{
    id: Option<widget::Id>,
    placeholder: String,
    value: Value,
    is_secure: bool,
    slots: Option<Slots>,
    font: Option<Font>,
    width: Length,
    /// Requested input height. Defaults to intrinsic sizing.
    height: Length,
    padding: Padding,
    join: Option<Join>,
    underline: bool,
    size: Option<Pixels>,
    line_height: Option<text::LineHeight>,
    letter_spacing: LetterSpacing,
    font_features: Vec<Feature>,
    alignment: alignment::Horizontal,
    on_focus: Option<Message>,
    on_blur: Option<Message>,
    on_input: Option<Box<dyn Fn(String) -> Message + 'a>>,
    on_paste: Option<Box<dyn Fn(String) -> Message + 'a>>,
    /// Whether the value is the app's (`true`) or kept in the widget tree.
    is_controlled: bool,
    is_disabled: bool,
    on_submit: Option<Message>,
    icon: Option<Icon>,
    class: Theme::Class<'a>,
    last_status: Option<Status>,
    renderer_: PhantomData<Renderer>,
}

/// The default [`Padding`] of a [`TextInput`].
pub const DEFAULT_PADDING: Padding = Padding::new(5.0);

impl<'a, Message, Theme, Renderer> TextInput<'a, Message, Theme, Renderer>
where
    Message: Clone,
    Theme: Catalog,
    Renderer: text::Renderer,
    Renderer::Paragraph: Caret,
{
    /// Creates a new [`TextInput`] with the given placeholder and
    /// its current value.
    pub fn new(placeholder: &str, value: &str) -> Self {
        TextInput {
            id: None,
            placeholder: String::from(placeholder),
            value: Value::new(value),
            is_secure: false,
            slots: None,
            font: None,
            width: Length::Fill,
            height: Length::Shrink,
            padding: DEFAULT_PADDING,
            join: None,
            underline: false,
            size: None,
            line_height: None,
            letter_spacing: LetterSpacing::default(),
            font_features: Vec::new(),
            alignment: alignment::Horizontal::Left,
            on_focus: None,
            on_blur: None,
            on_input: None,
            on_paste: None,
            is_controlled: true,
            is_disabled: false,
            on_submit: None,
            icon: None,
            class: Theme::default(),
            last_status: None,
            renderer_: PhantomData,
        }
    }

    pub(crate) fn underline(mut self, enabled: bool) -> Self {
        self.underline = enabled;
        self
    }

    pub(crate) fn join(mut self, join: Option<Join>) -> Self {
        self.join = join;
        self
    }

    /// Sets the [`widget::Id`] of the [`TextInput`].
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Converts the [`TextInput`] into a secure password input.
    pub fn secure(mut self, is_secure: bool) -> Self {
        self.is_secure = is_secure;
        self
    }

    pub(crate) fn slots(mut self, slots: Slots) -> Self {
        self.width = slots.total_width().into();
        self.height = slots.height.into();
        self.padding = Padding::ZERO;
        self.slots = Some(slots);
        self
    }

    fn insertion(&self, cursor: &Cursor, text: Value) -> Value {
        let Some(slots) = self.slots.as_ref() else {
            return text;
        };
        let removed = cursor
            .selection(&self.value)
            .map_or(0, |(left, right)| right - left);
        let capacity = slots.count.saturating_sub(self.value.len() - removed);
        Value::new(
            &text
                .to_string()
                .chars()
                .filter(|c| slots.accepts(*c))
                .take(capacity)
                .collect::<String>(),
        )
    }

    /// Sets the message that should be produced when the [`TextInput`] is
    /// focused.
    pub fn on_focus(mut self, on_focus: Message) -> Self {
        self.on_focus = Some(on_focus);
        self
    }

    /// Sets the message that should be produced when the [`TextInput`] is
    /// blurred.
    pub fn on_blur(mut self, on_blur: Message) -> Self {
        self.on_blur = Some(on_blur);
        self
    }

    /// Whether typing edits the value: enabled, and either uncontrolled or
    /// listening through [`on_input`](Self::on_input).
    fn is_editable(&self) -> bool {
        !self.is_disabled && (self.on_input.is_some() || !self.is_controlled)
    }

    /// Record an edit already applied to `self.value`: an uncontrolled input
    /// keeps it, and the change is published through `on_paste` (for a
    /// paste, when set) or `on_input`.
    fn changed(
        &self,
        uncontrolled: &mut Option<Value>,
        pending: &mut Option<Pending>,
        history: &mut History,
        (change, cursor): (Option<history::Change>, Cursor),
        is_paste: bool,
        shell: &mut Shell<'_, Message>,
    ) {
        history.edited(change, &self.value, cursor);
        // An input nobody listens to publishes nothing, so no rebuild would
        // draw the edit until the caret's next blink.
        shell.request_redraw();
        if !self.is_controlled {
            match uncontrolled {
                Some(value) => value.clone_from(&self.value),
                None => *uncontrolled = Some(self.value.clone()),
            }
        }

        let on_change = match &self.on_paste {
            Some(on_paste) if is_paste => Some(on_paste),
            _ => self.on_input.as_ref(),
        };

        if let Some(on_change) = on_change {
            self.publish(on_change, pending, shell);
        }
    }

    /// Publish the edited value and remember it while the application has
    /// not seen it: a view built before then still holds the value from
    /// before the edit, and the rest of the burst must edit this one instead.
    fn publish(
        &self,
        on_change: &dyn Fn(String) -> Message,
        pending: &mut Option<Pending>,
        shell: &mut Shell<'_, Message>,
    ) {
        let tracking = shell.publish_and_track(on_change(self.value.to_string()));

        *pending = self.is_controlled.then(|| Pending {
            value: self.value.clone(),
            tracking,
        });
    }

    /// Makes the [`TextInput`] uncontrolled: it starts with `value` and keeps
    /// its own value in the widget tree from then on. Edits still publish
    /// [`on_input`](Self::on_input), if set.
    pub fn uncontrolled(mut self, value: &str) -> Self {
        self.value = Value::new(value);
        self.is_controlled = false;
        self
    }

    /// Sets whether the [`TextInput`] is disabled: not focusable, not
    /// editable, painted with [`Status::Disabled`].
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.is_disabled = disabled;
        self
    }

    /// Sets the message that should be produced when some text is typed into
    /// the [`TextInput`].
    ///
    /// A controlled input without it is read-only.
    pub fn on_input(mut self, on_input: impl Fn(String) -> Message + 'a) -> Self {
        self.on_input = Some(Box::new(on_input));
        self
    }

    /// Sets the message that should be produced when some text is typed into
    /// the [`TextInput`], if `Some`.
    ///
    /// If `None`, the [`TextInput`] will be disabled.
    pub fn on_input_maybe(mut self, on_input: Option<impl Fn(String) -> Message + 'a>) -> Self {
        self.on_input = on_input.map(|f| Box::new(f) as _);
        self
    }

    /// Sets the message that should be produced when the [`TextInput`] is
    /// focused and the enter key is pressed.
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }

    /// Sets the message that should be produced when the [`TextInput`] is
    /// focused and the enter key is pressed, if `Some`.
    pub fn on_submit_maybe(mut self, on_submit: Option<Message>) -> Self {
        self.on_submit = on_submit;
        self
    }

    /// Sets the message that should be produced when some text is pasted into
    /// the [`TextInput`].
    pub fn on_paste(mut self, on_paste: impl Fn(String) -> Message + 'a) -> Self {
        self.on_paste = Some(Box::new(on_paste));
        self
    }

    /// Sets the message that should be produced when some text is pasted into
    /// the [`TextInput`], if `Some`.
    pub fn on_paste_maybe(mut self, on_paste: Option<impl Fn(String) -> Message + 'a>) -> Self {
        self.on_paste = on_paste.map(|f| Box::new(f) as _);
        self
    }

    /// Sets the [`Font`] of the [`TextInput`].
    ///
    /// [`Font`]: crate::core::Font
    pub fn font(mut self, font: impl Into<Font>) -> Self {
        let font = font.into();
        self.font = Some(font);
        self
    }

    /// Sets the [`Icon`] of the [`TextInput`].
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the width of the [`TextInput`].
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Set the input height directly to keep the focus ring outside the field bounds.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets the [`Padding`] of the [`TextInput`].
    pub fn padding<P: Into<Padding>>(mut self, padding: P) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets the text size of the [`TextInput`].
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Sets the [`text::LineHeight`] of the [`TextInput`].
    pub fn line_height(mut self, line_height: impl Into<text::LineHeight>) -> Self {
        self.line_height = Some(line_height.into());
        self
    }

    /// Sets spacing for the value and placeholder. Numbers use em units. Pass `Pixels` for fixed spacing.
    pub fn letter_spacing(mut self, spacing: impl Into<LetterSpacing>) -> Self {
        self.letter_spacing = spacing.into();
        self
    }

    /// Adds one OpenType feature to the value and placeholder.
    pub fn font_feature(mut self, feature: impl Into<Feature>) -> Self {
        self.font_features.push(feature.into());
        self
    }

    /// Replaces the value and placeholder's OpenType features.
    pub fn font_features(mut self, features: Vec<Feature>) -> Self {
        self.font_features = features;
        self
    }

    /// Sets the horizontal alignment of the [`TextInput`].
    pub fn align_x(mut self, alignment: impl Into<alignment::Horizontal>) -> Self {
        self.alignment = alignment.into();
        self
    }

    /// Sets the style of the [`TextInput`].
    #[must_use]
    pub fn style(mut self, style: impl Fn(&Theme, Status) -> Style + 'a) -> Self
    where
        Theme::Class<'a>: From<StyleFn<'a, Theme>>,
    {
        self.class = (Box::new(style) as StyleFn<'a, Theme>).into();
        self
    }

    /// Sets the style class of the [`TextInput`].
    #[must_use]
    pub fn class(mut self, class: impl Into<Theme::Class<'a>>) -> Self {
        self.class = class.into();
        self
    }

    /// Lays out the [`TextInput`], overriding its [`Value`] if provided.
    ///
    /// [`Renderer`]: text::Renderer
    pub fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
        value: Option<&Value>,
    ) {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();
        let value = value.unwrap_or(&self.value);

        let font = self.font.unwrap_or_else(|| renderer.font());
        let text_size = self.size.unwrap_or_else(|| renderer.text_size());
        let line_height = self.line_height.unwrap_or_else(|| renderer.line_height());
        let padding = self.padding.fit(Size::ZERO, limits.bounds());
        let height = line_height.to_absolute(text_size);

        let limits = limits.width(self.width).height(self.height).shrink(padding);
        let text_height = limits.resolve_height(height, 0.0);

        let placeholder_text = Text {
            font,
            line_height,
            content: self.placeholder.as_str(),
            bounds: Size::new(f32::INFINITY, text_height),
            size: text_size,
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Center,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
            ellipsis: text::Ellipsis::default(),
            letter_spacing: self.letter_spacing,
            font_features: self.font_features.clone(),
            font_variations: Vec::new(),
            hint_factor: renderer.hint_factor(),
            weight: None,
        };

        let _ = state.placeholder.update(placeholder_text.clone());

        let secure_value = self.is_secure.then(|| value.secure());
        let value = secure_value.as_ref().unwrap_or(value);

        if state.value.update(Text {
            content: value.as_str(),
            ..placeholder_text
        }) || state.offsets != value.offsets()
        {
            state.revision = state.revision.wrapping_add(1);
            state.offsets.clear();
            state.offsets.extend_from_slice(value.offsets());
        }

        let intrinsic = if value.as_str().is_empty() {
            state.placeholder.raw().min_width()
        } else {
            state.value.raw().min_width()
        };
        let bounds = |extra| {
            Size::new(
                limits.resolve_width(self.width, intrinsic + extra),
                text_height,
            )
        };

        if let Some(icon) = &self.icon {
            let mut content = [0; 4];

            let icon_text = Text {
                line_height,
                content: icon.code_point.encode_utf8(&mut content) as &_,
                font: icon.font,
                size: icon.size.unwrap_or_else(|| renderer.text_size()),
                bounds: Size::new(f32::INFINITY, text_height),
                align_x: text::Alignment::Center,
                align_y: alignment::Vertical::Center,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::None,
                ellipsis: text::Ellipsis::default(),
                letter_spacing: Default::default(),
                font_features: Vec::new(),
                font_variations: Vec::new(),
                hint_factor: renderer.hint_factor(),
                weight: None,
            };

            let _ = state.icon.update(icon_text);

            let icon_width = state.icon.min_width();
            let text_bounds = bounds(icon_width + icon.spacing);

            let (text_position, icon_position) = match icon.side {
                Side::Left => (
                    Point::new(padding.left + icon_width + icon.spacing, padding.top),
                    Point::new(padding.left, padding.top),
                ),
                Side::Right => (
                    Point::new(padding.left, padding.top),
                    Point::new(padding.left + text_bounds.width - icon_width, padding.top),
                ),
            };

            let (text_tree, icon_tree) = tree.children.split_at_mut(1);
            let (text_tree, icon_tree) = (&mut text_tree[0], &mut icon_tree[0]);

            text_tree.size = Size::new(
                (text_bounds.width - icon_width - icon.spacing).max(0.0),
                text_height,
            );
            text_tree.translation = text_position - Point::ORIGIN;

            icon_tree.size = Size::new(icon_width, text_bounds.height);
            icon_tree.translation = icon_position - Point::ORIGIN;

            tree.size = text_bounds.expand(padding);
        } else {
            let text_tree = &mut tree.children[0];
            let text_bounds = bounds(0.0);

            text_tree.size = text_bounds;
            text_tree.translation = Vector::new(padding.left, padding.top);

            tree.size = text_bounds.expand(padding);
        }

        state.reveal_cursor(tree.children[0].size.width, value);
        if state.is_focused() {
            state.measure(value);
        }
    }

    /// Extend the dragged selection to the character under `x`, held inside
    /// the visible text. Returns whether the selection changed.
    fn drag_to(
        &self,
        state: &mut State<Renderer::Paragraph>,
        text_bounds: Rectangle,
        x: f32,
    ) -> bool {
        let Some(drag) = state.is_dragging.clone() else {
            return false;
        };
        let alignment_offset = alignment_offset(
            text_bounds.width,
            state.value.raw().min_width(),
            self.alignment,
        );
        let target = (x - text_bounds.x - alignment_offset).clamp(0.0, text_bounds.width);

        let value = if self.is_secure {
            self.value.secure()
        } else {
            self.value.clone()
        };
        let position = find_cursor_position(text_bounds, &value, state, target).unwrap_or(0);
        let before = state.cursor;

        match drag {
            Drag::Select => {
                state
                    .cursor
                    .select_range(state.cursor.start(&value), position);
            }
            Drag::SelectWords { anchor } => {
                if position < anchor {
                    state.cursor.select_range(
                        self.value.next_end_of_word(anchor),
                        self.value.previous_start_of_word(position),
                    );
                } else {
                    state.cursor.select_range(
                        self.value.previous_start_of_word(anchor),
                        self.value.next_end_of_word(position),
                    );
                }
            }
        }

        state.keep_in_view(text_bounds.width, &value);

        if let Some(focus) = &mut state.is_focused {
            focus.updated_at = Instant::now();
        }

        before != state.cursor
    }

    fn input_method<'b>(
        &self,
        state: &'b State<Renderer::Paragraph>,
        text_layout: Layout,
        value: &Value,
    ) -> InputMethod<&'b str> {
        let Some(Focus {
            is_window_focused: true,
            ..
        }) = &state.is_focused
        else {
            return InputMethod::Disabled;
        };

        let text_bounds = text_layout.bounds();

        // A secure value has as many graphemes as the value it masks.
        let caret_index = match state.cursor.state(value) {
            cursor::State::Index(position) => position,
            cursor::State::Selection { start, end } => start.min(end),
        };

        let text = state.value.raw();
        let caret_x = state
            .measured_x(caret_index)
            .unwrap_or_else(|| cursor_x(&state.value, &state.offsets, caret_index));
        let scroll_offset = state.scroll_offset;

        let alignment_offset =
            alignment_offset(text_bounds.width, text.min_width(), self.alignment);

        let x = (text_bounds.x + caret_x).floor() - scroll_offset + alignment_offset;

        InputMethod::Enabled {
            cursor: Rectangle::new(
                Point::new(x, text_bounds.y),
                Size::new(1.0, text_bounds.height),
            ),
            purpose: if self.is_secure {
                input_method::Purpose::Secure
            } else {
                input_method::Purpose::Normal
            },
            preedit: state.preedit.as_ref().map(input_method::Preedit::as_ref),
        }
    }

    /// Draws the [`TextInput`] with the given [`Renderer`], overriding its
    /// [`Value`] if provided.
    ///
    /// [`Renderer`]: text::Renderer
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        layout: Layout,
        _cursor: mouse::Cursor,
        value: Option<&Value>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State<Renderer::Paragraph>>();
        // A secure value draws its own paragraph and has as many graphemes
        // as the value it masks, so the frame reads the value unmasked.
        let value = value.unwrap_or(&self.value);
        let is_disabled = self.is_disabled;

        let bounds = layout.bounds();

        let mut children_layout = layout.iter(&tree.children);
        let text_bounds = children_layout.next().unwrap().0.bounds();

        let status = self.last_status.unwrap_or(if is_disabled {
            Status::Disabled
        } else {
            Status::Active
        });
        let style = theme.style(&self.class, status);
        if let Some(slots) = &self.slots {
            let active = state
                .is_focused
                .as_ref()
                .filter(|f| f.is_window_focused)
                .map(|_| state.cursor.end(value).min(slots.count - 1));
            let caret_visible = state.is_focused.as_ref().is_some_and(|focus| {
                ((focus.now - focus.updated_at).as_millis() / CURSOR_BLINK_INTERVAL_MILLIS)
                    .is_multiple_of(2)
            });
            let glyphs = if self.is_secure {
                value.secure()
            } else {
                value.clone()
            }
            .to_string()
            .chars()
            .collect::<Vec<_>>();
            let selection = state.cursor.selection(value);
            for i in 0..slots.count {
                let cell = Rectangle {
                    x: bounds.x + slots.x(i),
                    y: bounds.y,
                    width: slots.width,
                    height: slots.height,
                };
                let first = i % slots.group == 0;
                let last = (i + 1) % slots.group == 0 || i + 1 == slots.count;
                let selected = selection.is_some_and(|(a, b)| (a..b).contains(&i));
                let mut border = style.border;
                border.radius = Radius::default()
                    .left(if first { 8. } else { 0. })
                    .right(if last { 8. } else { 0. });
                if Some(i) == active
                    && let Some(ring) = style.ring
                {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: cell.expand(ring.width),
                            border: Border::default().rounded(border.radius),
                            ..Default::default()
                        },
                        ring.color,
                    );
                }
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: cell,
                        border,
                        ..Default::default()
                    },
                    if selected {
                        Background::Color(style.selection)
                    } else {
                        style.background.clone()
                    },
                );
                if first && i > 0 {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: cell.x - 17.,
                                y: cell.center_y(),
                                width: 10.,
                                height: 1.,
                            },
                            ..Default::default()
                        },
                        style.value,
                    );
                }
                if let Some(c) = glyphs.get(i) {
                    renderer.fill_text(
                        Text {
                            content: c.to_string(),
                            font: self.font.unwrap_or_else(|| renderer.font()),
                            size: Pixels(if slots.height >= 44. { 20. } else { 14. }),
                            line_height: Default::default(),
                            bounds: cell.size(),
                            align_x: text::Alignment::Center,
                            align_y: alignment::Vertical::Center,
                            shaping: Default::default(),
                            wrapping: Default::default(),
                            ellipsis: Default::default(),
                            letter_spacing: Default::default(),
                            font_features: Vec::new(),
                            font_variations: Vec::new(),
                            weight: None,
                            hint_factor: None,
                        },
                        cell.center(),
                        style.value,
                        *viewport,
                    );
                } else if active == Some(i) && caret_visible {
                    renderer.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle {
                                x: edit::snap(
                                    cell.center_x(),
                                    renderer.scale().map_or(1.0, renderer::Scale::total),
                                ),
                                y: cell.center_y() - 8.,
                                width: 1.,
                                height: 16.,
                            },
                            ..Default::default()
                        },
                        style.value,
                    );
                }
            }
            return;
        }

        // Animate the border color over 150 ms. The focus ring follows the current focus state
        // immediately.
        let now = Instant::now();
        // Filled fields can express hover through their background alone.
        // For a bare rule, interpolate toward focus if the edge did not change.
        let edge = |status, color: Color| {
            if self.underline
                && status == Status::Hovered
                && color == theme.style(&self.class, Status::Active).border.color
            {
                let focus = Status::Focused { is_hovered: true };
                color.mix(theme.style(&self.class, focus).border.color, 0.5)
            } else {
                color
            }
        };
        let border_color = if !is_disabled && state.focus_anim.is_animating(now) {
            let hovered = matches!(
                status,
                Status::Hovered | Status::Focused { is_hovered: true }
            );
            let rest = if hovered {
                Status::Hovered
            } else {
                Status::Active
            };
            let focused = Status::Focused {
                is_hovered: hovered,
            };
            state.focus_anim.interpolate(
                edge(rest, theme.style(&self.class, rest).border.color),
                theme.style(&self.class, focused).border.color,
                now,
            )
        } else {
            edge(status, style.border.color)
        };
        let mut animated_border = Border {
            color: border_color,
            ..style.border
        };

        if let Some(join) = self.join {
            animated_border.radius = join.radius(animated_border.radius);
        }

        // The resolved style owns the ring. Validation can request one at rest.
        if !self.underline
            && let Some(ring) = style.ring
        {
            let r = ring.width;
            let mut radius = animated_border.radius;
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

        let mut surface = renderer::Quad {
            bounds,
            border: animated_border,
            ..renderer::Quad::default()
        };
        let background = if self.underline {
            let focused = matches!(status, Status::Focused { .. });
            let height = bounds.height.min(if focused { 2. } else { 1. });
            surface.bounds.y += bounds.height - height;
            surface.bounds.height = height;
            surface.border = Border::default();
            Background::Color(border_color)
        } else {
            style.background.clone()
        };

        join::paint(
            renderer,
            surface,
            background,
            self.join,
            *viewport,
            |renderer| {
                if self.icon.is_some() {
                    let (icon_layout, _) = children_layout.next().unwrap();

                    let icon = state.icon.raw();

                    renderer.fill_paragraph(
                        icon,
                        icon_layout.bounds().anchor(
                            icon.min_bounds(),
                            Alignment::Center,
                            Alignment::Center,
                        ),
                        style.icon,
                        *viewport,
                    );
                }

                let is_empty = value.is_empty();

                let offset = if state.is_focused() {
                    state.scroll_offset
                } else {
                    0.0
                };

                // Center the caret in the line box and limit its height to the text size.
                let text_size = self.size.unwrap_or_else(|| renderer.text_size()).0;
                let caret_height = text_size.min(text_bounds.height);
                let caret_y = text_bounds.y + (text_bounds.height - caret_height) * 0.5;

                let (highlight, selected_text) = theme.selection_colors(&style);
                let (cursor, is_selecting) = if let Some(focus) = state
                    .is_focused
                    .as_ref()
                    .filter(|focus| focus.is_window_focused)
                {
                    match state.cursor.state(value) {
                        cursor::State::Index(position) => {
                            let text_value_width =
                                state.measured_x(position).unwrap_or_else(|| {
                                    cursor_x(&state.value, &state.offsets, position)
                                });

                            let is_cursor_visible = !is_disabled
                                && ((focus.now - focus.updated_at).as_millis()
                                    / CURSOR_BLINK_INTERVAL_MILLIS)
                                    .is_multiple_of(2);

                            // Overwrite mode draws a block over the character
                            // after the caret, measured in `update`.
                            let block = state.overwrite.then(|| {
                                state
                                    .measured_x(position + 1)
                                    .filter(|_| position < value.len())
                                    .map_or(caret_height * 0.4, |x| x - text_value_width)
                            });
                            let cursor = if is_cursor_visible {
                                Some((
                                    renderer::Quad {
                                        bounds: Rectangle {
                                            x: text_bounds.x + text_value_width,
                                            y: caret_y,
                                            width: block.unwrap_or(if renderer::CRISP {
                                                (1.0 / renderer.hint_factor().unwrap_or(1.0))
                                                    .max(1.0)
                                            } else {
                                                1.0
                                            }),
                                            height: caret_height,
                                        },
                                        ..renderer::Quad::default()
                                    },
                                    if block.is_some() {
                                        style.value.scale_alpha(0.4)
                                    } else {
                                        style.value
                                    },
                                ))
                            } else {
                                None
                            };

                            (cursor, false)
                        }
                        cursor::State::Selection { start, end } => {
                            let left = start.min(end);
                            let right = end.max(start);

                            let left_position = state
                                .measured_x(left)
                                .unwrap_or_else(|| cursor_x(&state.value, &state.offsets, left));
                            let right_position = state
                                .measured_x(right)
                                .unwrap_or_else(|| cursor_x(&state.value, &state.offsets, right));

                            let width = right_position - left_position;

                            (
                                Some((
                                    renderer::Quad {
                                        bounds: Rectangle {
                                            x: text_bounds.x + left_position,
                                            y: text_bounds.y,
                                            width,
                                            height: text_bounds.height,
                                        },
                                        ..renderer::Quad::default()
                                    },
                                    highlight,
                                )),
                                true,
                            )
                        }
                    }
                } else {
                    (None, false)
                };

                let draw = |renderer: &mut Renderer, viewport| {
                    let paragraph = if is_empty
                        && state
                            .preedit
                            .as_ref()
                            .map(|preedit| preedit.content.is_empty())
                            .unwrap_or(true)
                    {
                        state.placeholder.raw()
                    } else {
                        state.value.raw()
                    };

                    let alignment_offset =
                        alignment_offset(text_bounds.width, paragraph.min_width(), self.alignment);

                    // Whole physical pixels: a caret or a selection edge
                    // between two is drawn as a blur across both.
                    let scale = renderer.scale().map_or(1.0, renderer::Scale::total);
                    let cursor = cursor.map(|(quad, color)| {
                        let bounds = quad.bounds + Vector::new(alignment_offset - offset, 0.0);
                        let left = edit::snap(bounds.x, scale);
                        let right =
                            edit::snap(bounds.x + bounds.width, scale).max(left + 1.0 / scale);
                        let bounds = Rectangle {
                            x: left,
                            width: right - left,
                            ..bounds
                        };
                        (renderer::Quad { bounds, ..quad }, color)
                    });

                    if let Some((cursor, color)) = cursor {
                        renderer.fill_quad(cursor, color);
                    } else {
                        renderer.fill_quad(renderer::Quad::default(), Color::TRANSPARENT);
                    }

                    let origin = text_bounds.anchor(
                        paragraph.min_bounds(),
                        Alignment::Start,
                        Alignment::Center,
                    ) + Vector::new(alignment_offset - offset, 0.);
                    renderer.fill_paragraph(
                        paragraph,
                        origin,
                        if is_empty {
                            style.placeholder
                        } else {
                            style.value
                        },
                        viewport,
                    );
                    if is_selecting
                        && selected_text != style.value
                        && let Some((selection, _)) = cursor
                        && let Some(clip) = selection
                            .bounds
                            .intersection(&text_bounds)
                            .and_then(|bounds| bounds.intersection(&viewport))
                    {
                        renderer.with_layer(clip, |renderer| {
                            renderer.fill_paragraph(paragraph, origin, selected_text, clip);
                        });
                    }
                };

                if is_selecting {
                    renderer.with_layer(text_bounds, |renderer| draw(renderer, *viewport));
                } else {
                    draw(renderer, text_bounds);
                }
            },
        );
    }
}

impl<Message, Theme, Renderer> widget::Meta for TextInput<'_, Message, Theme, Renderer>
where
    Theme: Catalog,
    Renderer: text::Renderer,
    Renderer::Paragraph: Caret,
{
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for TextInput<'_, Message, Theme, Renderer>
where
    Message: Clone,
    Theme: Catalog + edit::Themed<Message, Renderer>,
    Renderer: text::Renderer,
    Renderer::Paragraph: Caret,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph>::new())
    }

    fn diff(&mut self, tree: &mut Tree) {
        // The children of the tree are the text and the icon, if any; they
        // only carry their geometry, so no state is needed.
        tree.children
            .resize_with(1 + usize::from(self.icon.is_some()), Tree::empty);

        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();

        if self.is_disabled {
            state.is_focused = None;
            state.preedit = None;
            state.menu = edit::Menu::default();
        }

        // Stop pasting if input becomes read-only
        if !self.is_editable() {
            state.is_pasting = None;
        }

        if self.is_controlled {
            state.uncontrolled = None;
            // While the application has not seen the last edit, the value it
            // gave this view predates the edit: keep editing the edit. Once
            // it has, its value wins, whether it took, rewrote or refused it.
            match state.pending.take() {
                Some(pending) if !pending.tracking.is_processed() => {
                    self.value.clone_from(&pending.value);
                    state.pending = Some(pending);
                }
                _ => {}
            }
            state.history.sync(&self.value);
        } else {
            let value = state.uncontrolled.get_or_insert_with(|| self.value.clone());
            self.value.clone_from(value);
        }
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: Length::Shrink,
        }
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) {
        self.layout(tree, renderer, limits, None);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        _viewport: &Rectangle,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree.state.downcast_mut::<State<Renderer::Paragraph>>();

        operation.text_input(self.id.as_ref(), layout.bounds(), state);
        if !self.is_disabled {
            operation.focusable(self.id.as_ref(), layout.bounds(), state);
            // Text entry always shows its ring, so its focus reads as keyboard
            // focus and a write to the copy is moot.
            let mut ring = focus::State {
                focused: state.is_focused(),
                keyboard: true,
            };
            operation.custom(self.id.as_ref(), layout.bounds(), &mut ring);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &Renderer,
        _viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, Renderer>> {
        let state = state::<Renderer>(tree);
        if !state.menu.is_open() {
            return Vec::new();
        }
        let selected = !self.is_secure && state.cursor.selection(&self.value).is_some();
        let available = edit::Available {
            undo: Some(self.is_editable() && state.history.can_undo()),
            redo: Some(self.is_editable() && state.history.can_redo()),
            cut: selected && self.is_editable(),
            copy: selected,
            paste: self.is_editable(),
            select_all: !self.value.is_empty(),
        };

        Theme::menu(
            &mut state.menu,
            available,
            layout.bounds(),
            translation,
            renderer,
            window,
        )
        .into_iter()
        .collect()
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
        // A middle press pastes the primary selection where it lands, on Linux.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Middle)) = event
            && edit::has_primary()
            && self.is_editable()
            && cursor
                .position_over(layout.bounds())
                .is_some_and(|position| viewport.contains(position))
        {
            for event in [
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ] {
                self.update(tree, &event, layout, cursor, renderer, shell, viewport);
            }
            let input = state::<Renderer>(tree);
            shell.read_clipboard(clipboard::Kind::Primary);
            input.is_pasting = Some(Paste::Reading);
            shell.capture_event();
            return;
        }

        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) = event
            && !self.is_disabled
        {
            let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
            let bounds = layout.bounds();
            let Some(position) = cursor
                .position_over(bounds)
                .filter(|position| viewport.contains(*position))
            else {
                // A press elsewhere takes the focus away, as a left press does.
                if state::<Renderer>(tree).is_focused.is_some() {
                    let cursor = mouse::Cursor::Unavailable;
                    self.update(tree, &press, layout, cursor, renderer, shell, viewport);
                }
                return;
            };
            // Focus and put the caret under the pointer, unless the press
            // lands inside the selection.
            let input = state::<Renderer>(tree);
            let (before, last_click) = (input.cursor, input.last_click);
            let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
            for event in [press, release] {
                self.update(tree, &event, layout, cursor, renderer, shell, viewport);
            }
            let input = state::<Renderer>(tree);
            input.last_click = last_click;
            let caret = match input.cursor.state(&self.value) {
                cursor::State::Index(index) => index,
                cursor::State::Selection { end, .. } => end,
            };
            if before
                .selection(&self.value)
                .is_some_and(|(start, end)| (start..=end).contains(&caret))
            {
                input.cursor = before;
            }
            input
                .menu
                .open(position - Vector::new(bounds.x, bounds.y), false, shell);
            shell.capture_event();
            return;
        }

        let (text_layout, _) = layout.iter(&tree.children).next().unwrap();

        let update_cache = |state: &mut State<Renderer::Paragraph>, value: &Value| {
            let masked = self.is_secure.then(|| value.secure());
            let value = masked.as_ref().unwrap_or(value);
            replace_paragraph(
                renderer,
                state,
                text_layout,
                value,
                self.font,
                self.size,
                self.line_height,
            );

            let text_bounds = text_layout.bounds();
            state.reveal_cursor(text_bounds.width, value);
        };

        // Detect focus changes from operations (e.g., Tab key)
        {
            let state = state::<Renderer>(tree);
            let is_focused = state.is_focused.is_some();
            if is_focused != state.was_focused {
                if is_focused {
                    if let Some(on_focus) = &self.on_focus {
                        shell.publish(on_focus.clone());
                    }
                } else if let Some(on_blur) = &self.on_blur {
                    shell.publish(on_blur.clone());
                }
                state.was_focused = is_focused;
            }
        }

        // HTML semantics: a disabled input is not focusable and shouldn't
        // react to clicks at all — no focus mutation, no cursor placement,
        // no `on_focus`/`on_blur` publish.
        let is_disabled = self.is_disabled;

        let input = state::<Renderer>(tree);
        let platform = Platform::current();
        let intent = input
            .menu
            .take()
            .map(Intent::Command)
            .or_else(|| match event {
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key,
                    physical_key,
                    modifiers,
                    ..
                }) if input.is_focused.is_some() && !is_disabled => {
                    edit::resolve(key, *physical_key, *modifiers, platform, false)
                }
                Event::Edit(command)
                    if input
                        .is_focused
                        .as_ref()
                        .is_some_and(|focus| focus.is_window_focused)
                        && !is_disabled =>
                {
                    let command = Command::from(*command);
                    (!command.edits() || self.is_editable()).then_some(Intent::Command(command))
                }
                _ => None,
            });

        if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
            && input.is_focused.is_some()
            && !is_disabled
            && edit::opens_menu(key, *modifiers)
        {
            let bounds = layout.bounds();
            let at = match self.input_method(input, text_layout, &self.value) {
                InputMethod::Enabled { cursor, .. } => {
                    Point::new(cursor.x - bounds.x, cursor.y + cursor.height - bounds.y)
                }
                InputMethod::Disabled => Point::new(0.0, bounds.height),
            };
            input.menu.open(at, true, shell);
            shell.capture_event();
            return;
        }

        if let Some(intent) = intent
            && !matches!(intent, Intent::Command(_))
        {
            if matches!(intent, Intent::Scroll(_)) {
                return;
            }
            shell.capture_event();

            let len = self.value.len();
            let (anchor, caret) = match input.cursor.state(&self.value) {
                cursor::State::Index(index) => (index, index),
                cursor::State::Selection { start, end } => (start, end),
            };
            let selection = input.cursor.selection(&self.value);
            let secure = self.is_secure;
            let value = &self.value;
            // Where `motion` from `from` lands on one line.
            let land = |motion: Motion, from: usize| match motion {
                Motion::Left => from.saturating_sub(1),
                Motion::Right => (from + 1).min(len),
                Motion::WordLeft if secure => 0,
                Motion::WordRight if secure => len,
                Motion::WordLeft => value.word_left(from, platform),
                Motion::WordRight => value.word_right(from, platform),
                Motion::LineStart
                | Motion::ParagraphStart
                | Motion::ParagraphBackward
                | Motion::Up
                | Motion::PageUp
                | Motion::DocumentStart => 0,
                Motion::LineEnd
                | Motion::ParagraphEnd
                | Motion::ParagraphForward
                | Motion::Down
                | Motion::PageDown
                | Motion::DocumentEnd => len,
            };
            let (left, right) = (anchor.min(caret), anchor.max(caret));
            let before = input.cursor;

            let edit = match intent {
                Intent::Move(Motion::Left) => {
                    input.cursor.move_left(&self.value);
                    None
                }
                Intent::Move(Motion::Right) => {
                    input.cursor.move_right(&self.value);
                    None
                }
                Intent::Move(motion @ Motion::WordLeft) => {
                    input.cursor.move_to(land(motion, left));
                    None
                }
                Intent::Move(motion @ Motion::WordRight) => {
                    input.cursor.move_to(land(motion, right));
                    None
                }
                Intent::Move(motion) => {
                    input.cursor.move_to(land(motion, caret));
                    None
                }
                Intent::Select(motion) => {
                    input.cursor.select_range(anchor, land(motion, caret));
                    None
                }
                Intent::Deselect => {
                    input.cursor.move_to(caret);
                    None
                }
                _ if !self.is_editable() => return,
                Intent::Delete(motion) => {
                    let one = selection.is_none() && matches!(motion, Motion::Left | Motion::Right);
                    let kind = if one {
                        history::Kind::Deleting
                    } else {
                        history::Kind::Other
                    };
                    if selection.is_none() && !one {
                        let to = land(motion, caret);
                        if to == caret {
                            return;
                        }
                        input.history.record(kind, input.cursor);
                        input.cursor.select_range(caret, to);
                    } else {
                        input.history.record(kind, input.cursor);
                    }
                    let mut editor = Editor::new(&mut self.value, &mut input.cursor);
                    Some(if motion == Motion::Right && one {
                        editor.delete()
                    } else {
                        editor.backspace()
                    })
                }
                Intent::Kill => {
                    let (start, end) = selection.unwrap_or((caret, len));
                    if start == end {
                        return;
                    }
                    if !secure {
                        kill::push(self.value.select(start, end).as_str());
                    }
                    input.history.record(history::Kind::Other, input.cursor);
                    input.cursor.select_range(start, end);
                    Some(Editor::new(&mut self.value, &mut input.cursor).backspace())
                }
                Intent::Yank => {
                    let Some(text) = kill::yank() else {
                        return;
                    };
                    let content = self.insertion(&input.cursor, Value::new(&text));
                    input.history.record(history::Kind::Other, input.cursor);
                    Some(Editor::new(&mut self.value, &mut input.cursor).paste(content))
                }
                Intent::Transpose => {
                    let at = if caret == len {
                        caret.saturating_sub(1)
                    } else {
                        caret
                    };
                    if selection.is_some() || at == 0 || at >= len {
                        return;
                    }
                    let swapped = format!(
                        "{}{}",
                        self.value.select(at, at + 1),
                        self.value.select(at - 1, at)
                    );
                    input.history.record(history::Kind::Other, input.cursor);
                    input.cursor.select_range(at - 1, at + 1);
                    Some(
                        Editor::new(&mut self.value, &mut input.cursor).paste(Value::new(&swapped)),
                    )
                }
                Intent::Overwrite => {
                    input.overwrite = !input.overwrite;
                    None
                }
                // A line has no middle to scroll to.
                Intent::Command(_) | Intent::Scroll(_) | Intent::OpenLine | Intent::Center => {
                    return;
                }
            };

            let edited = edit.is_some();
            if let Some(change) = edit {
                self.changed(
                    &mut input.uncontrolled,
                    &mut input.pending,
                    &mut input.history,
                    (change, input.cursor),
                    false,
                    shell,
                );
                update_cache(input, &self.value);
            } else if before != input.cursor {
                let text_bounds = text_layout.bounds();
                input.reveal_cursor(text_bounds.width, &self.value);
                shell.request_redraw();
            }
            if let Some(focus) = &mut input.is_focused
                && (edited || before != input.cursor)
            {
                focus.updated_at = Instant::now();
            }
            if matches!(intent, Intent::Select(_)) && !secure {
                let selection = input.cursor.selection(&self.value);
                edit::share(shell, || {
                    selection.map(|(start, end)| self.value.select(start, end).to_string())
                });
            }
            input.history.follow(input.cursor);
            input.measure(&self.value);
            return;
        }

        if let Some(Intent::Command(command)) = intent {
            shell.capture_event();

            let is_editable = self.is_editable();
            let selection = input
                .cursor
                .selection(&self.value)
                .filter(|_| !self.is_secure);

            match command {
                Command::Copy | Command::Cut => {
                    let Some((start, end)) = selection else {
                        return;
                    };
                    let is_cut = command == Command::Cut;
                    if is_cut && !is_editable {
                        return;
                    }

                    shell.write_clipboard(clipboard::Content::Text(
                        self.value.select(start, end).to_string(),
                    ));

                    if is_cut {
                        input.history.record(history::Kind::Other, input.cursor);
                        let mut editor = Editor::new(&mut self.value, &mut input.cursor);
                        let change = editor.delete();

                        self.changed(
                            &mut input.uncontrolled,
                            &mut input.pending,
                            &mut input.history,
                            (change, input.cursor),
                            false,
                            shell,
                        );
                    }
                }
                Command::Paste => {
                    if !is_editable {
                        return;
                    }

                    // The read pastes when it arrives, even after the key is released.
                    if input.is_pasting.is_none() {
                        shell.read_clipboard(clipboard::Kind::Text);
                        input.is_pasting = Some(Paste::Reading);
                    }
                    return;
                }
                Command::SelectAll => {
                    input.cursor.select_all(&self.value);
                    if !self.is_secure {
                        edit::share(shell, || Some(self.value.to_string()));
                    }
                }
                Command::Undo | Command::Redo => {
                    if !is_editable {
                        return;
                    }
                    let step = if command == Command::Undo {
                        input.history.undo(&mut self.value)
                    } else {
                        input.history.redo(&mut self.value)
                    };
                    let Some(cursor) = step else {
                        return;
                    };
                    input.cursor = cursor;
                    if !self.is_controlled {
                        input.uncontrolled = Some(self.value.clone());
                    }
                    if let Some(on_input) = &self.on_input {
                        self.publish(on_input, &mut input.pending, shell);
                    }
                }
            }

            if let Some(focus) = &mut input.is_focused {
                focus.updated_at = Instant::now();
            }

            update_cache(input, &self.value);
            shell.request_redraw();
            return;
        }

        match &event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if !is_disabled =>
            {
                let state = state::<Renderer>(tree);
                let cursor_before = state.cursor;
                let was_focused = state.is_focused.is_some();

                let click_position = cursor.position_over(layout.bounds());

                // An unfocused input is drawn from its start, so the press
                // hits the text where it is drawn.
                if !was_focused {
                    state.scroll_offset = 0.0;
                }

                state.is_focused = if click_position.is_some() {
                    let now = Instant::now();

                    if !was_focused && let Some(on_focus) = &self.on_focus {
                        shell.publish(on_focus.clone());
                    }

                    Some(Focus {
                        updated_at: now,
                        now,
                        is_window_focused: true,
                    })
                } else {
                    if was_focused && let Some(on_blur) = &self.on_blur {
                        shell.publish(on_blur.clone());
                    }

                    None
                };

                state.was_focused = state.is_focused.is_some();

                if let Some(cursor_position) = click_position {
                    let target = {
                        let text_bounds = text_layout.bounds();

                        let alignment_offset = alignment_offset(
                            text_bounds.width,
                            state.value.raw().min_width(),
                            self.alignment,
                        );

                        cursor_position.x - text_bounds.x - alignment_offset
                    };

                    let click =
                        mouse::Click::new(cursor_position, mouse::Button::Left, state.last_click);

                    match click.kind() {
                        click::Kind::Single => {
                            let position = if let Some(slots) = &self.slots {
                                Some(
                                    slots
                                        .hit(cursor_position.x - layout.bounds().x)
                                        .min(self.value.len()),
                                )
                            } else {
                                // A press in the padding hits the nearest visible character.
                                let target = target.clamp(0.0, text_layout.bounds().width);
                                let value = if self.is_secure {
                                    self.value.secure()
                                } else {
                                    self.value.clone()
                                };

                                find_cursor_position(text_layout.bounds(), &value, state, target)
                            }
                            .unwrap_or(0);

                            if state.keyboard_modifiers.shift() {
                                state
                                    .cursor
                                    .select_range(state.cursor.start(&self.value), position);
                            } else {
                                state.cursor.move_to(position);
                            }

                            state.is_dragging = Some(Drag::Select);
                        }
                        click::Kind::Double => {
                            if self.is_secure {
                                state.cursor.select_all(&self.value);

                                state.is_dragging = None;
                            } else {
                                let position = find_cursor_position(
                                    text_layout.bounds(),
                                    &self.value,
                                    state,
                                    target.clamp(0.0, text_layout.bounds().width),
                                )
                                .unwrap_or(0);

                                state.cursor.select_range(
                                    self.value.previous_start_of_word(position),
                                    self.value.next_end_of_word(position),
                                );

                                state.is_dragging = Some(Drag::SelectWords { anchor: position });
                            }
                        }
                        click::Kind::Triple => {
                            state.cursor.select_all(&self.value);
                            state.is_dragging = None;
                        }
                    }

                    state.keep_in_view(text_layout.bounds().width, &self.value);

                    state.last_click = Some(click);

                    if cursor_before != state.cursor {
                        shell.request_redraw();
                    }

                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. })
            | Event::Touch(touch::Event::FingerLost { .. }) => {
                let state = state::<Renderer>(tree);
                state.is_dragging = None;
                state.drag_x = None;
                state.drag_frame = None;
            }
            Event::Mouse(mouse::Event::CursorMoved { position })
            | Event::Touch(touch::Event::FingerMoved { position, .. }) => {
                let state = state::<Renderer>(tree);

                if state.is_dragging.is_some() {
                    // A scroller translates the cursor into the input's
                    // coordinates; the event's position stays in the window's.
                    let x = match event {
                        Event::Mouse(_) => cursor.observe().position().map_or(position.x, |p| p.x),
                        _ => position.x,
                    };
                    let text_bounds = text_layout.bounds();
                    state.drag_x = Some(x);

                    if self.drag_to(state, text_bounds, x) {
                        shell.request_redraw();
                    }

                    // Past either edge, the next frames scroll the text.
                    if !(text_bounds.x..=text_bounds.x + text_bounds.width).contains(&x) {
                        shell.request_redraw();
                    }

                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                text,
                modifiers,
                ..
            }) => {
                let state = state::<Renderer>(tree);

                if let Some(focus) = &mut state.is_focused {
                    if let Some(text) = text
                        .as_ref()
                        .filter(|_| !edit::is_shortcut(*modifiers, platform))
                    {
                        if !self.is_editable() {
                            return;
                        }

                        state.is_pasting = None;

                        if let Some(c) = text.chars().next().filter(|c| !c.is_control()) {
                            if let Some(slots) = &self.slots
                                && (!slots.accepts(c)
                                    || (self.value.len() >= slots.count
                                        && state.cursor.selection(&self.value).is_none()))
                            {
                                shell.capture_event();
                                return;
                            }

                            let caret = state.cursor.end(&self.value);
                            if state.overwrite
                                && state.cursor.selection(&self.value).is_none()
                                && caret < self.value.len()
                            {
                                state.history.record(history::Kind::Other, state.cursor);
                                state.cursor.select_range(caret, caret + 1);
                            } else {
                                state.history.record(history::Kind::Typing, state.cursor);
                            }
                            let mut editor = Editor::new(&mut self.value, &mut state.cursor);

                            let change = editor.insert(c);

                            self.changed(
                                &mut state.uncontrolled,
                                &mut state.pending,
                                &mut state.history,
                                (change, state.cursor),
                                false,
                                shell,
                            );
                            shell.capture_event();

                            focus.updated_at = Instant::now();
                            update_cache(state, &self.value);
                            return;
                        }
                    }

                    if let keyboard::Key::Named(key::Named::Enter) = key.as_ref()
                        && let Some(on_submit) = self.on_submit.clone()
                    {
                        shell.publish(on_submit);
                        shell.capture_event();
                    }
                }
            }
            Event::Keyboard(keyboard::Event::KeyReleased { key, .. }) => {
                let state = state::<Renderer>(tree);

                if state.is_focused.is_some()
                    && let keyboard::Key::Character("v") = key.as_ref()
                {
                    shell.capture_event();
                }
            }
            Event::Clipboard(clipboard::Event::Read(Err(_))) => {
                let state = state::<Renderer>(tree);

                state.is_pasting = None;
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                let state = state::<Renderer>(tree);

                state.keyboard_modifiers = *modifiers;
            }
            Event::Clipboard(clipboard::Event::Read(Ok(content))) => {
                let state = state::<Renderer>(tree);
                let is_reading = state.is_pasting.take().is_some();

                if !self.is_editable() {
                    return;
                }

                let Some(focus) = &mut state.is_focused else {
                    return;
                };

                if let clipboard::Content::Text(text) = content.as_ref()
                    && is_reading
                {
                    let content = self.insertion(&state.cursor, Value::new(text));
                    state.history.record(history::Kind::Other, state.cursor);
                    let mut editor = Editor::new(&mut self.value, &mut state.cursor);
                    let change = editor.paste(content);

                    self.changed(
                        &mut state.uncontrolled,
                        &mut state.pending,
                        &mut state.history,
                        (change, state.cursor),
                        true,
                        shell,
                    );
                    shell.capture_event();

                    focus.updated_at = Instant::now();
                    update_cache(state, &self.value);
                    return;
                }
            }
            Event::InputMethod(event) => match event {
                input_method::Event::Opened | input_method::Event::Closed => {
                    let state = state::<Renderer>(tree);

                    state.preedit = matches!(event, input_method::Event::Opened)
                        .then(input_method::Preedit::new);

                    shell.request_redraw();
                }
                input_method::Event::Preedit(content, selection) => {
                    let state = state::<Renderer>(tree);

                    if let Some(focus) = &mut state.is_focused {
                        focus.updated_at = Instant::now();
                        state.preedit = Some(input_method::Preedit {
                            content: content.to_owned(),
                            selection: selection.clone(),
                            text_size: self.size,
                        });

                        shell.request_redraw();
                    }
                }
                input_method::Event::Commit(text) => {
                    let state = state::<Renderer>(tree);

                    if let Some(focus) = &mut state.is_focused {
                        if !self.is_editable() {
                            return;
                        }

                        let content = self.insertion(&state.cursor, Value::new(text));
                        state.history.record(history::Kind::Other, state.cursor);
                        let mut editor = Editor::new(&mut self.value, &mut state.cursor);
                        let change = editor.paste(content);

                        focus.updated_at = Instant::now();
                        state.is_pasting = None;

                        self.changed(
                            &mut state.uncontrolled,
                            &mut state.pending,
                            &mut state.history,
                            (change, state.cursor),
                            false,
                            shell,
                        );
                        shell.capture_event();

                        update_cache(state, &self.value);
                    }
                }
            },
            Event::Window(window::Event::Unfocused) => {
                let state = state::<Renderer>(tree);

                if let Some(focus) = &mut state.is_focused {
                    focus.is_window_focused = false;
                }
            }
            Event::Window(window::Event::Focused) => {
                let state = state::<Renderer>(tree);

                if let Some(focus) = &mut state.is_focused {
                    focus.is_window_focused = true;
                    focus.updated_at = Instant::now();

                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let state = state::<Renderer>(tree);

                // Drive the focused-border-color tween (150ms cubic-bezier).
                // Disabled inputs don't react to focus visually — keep the
                // animation pinned to `false` so the border stays at the
                // resolved Disabled style.
                let is_focused = state.is_focused.is_some() && !self.is_disabled;
                if is_focused != state.focus_anim.value() {
                    state.focus_anim.go_mut(is_focused, *now);
                }
                if state.focus_anim.is_animating(*now) {
                    shell.request_redraw();
                }

                if state.is_dragging.is_some()
                    && let Some(x) = state.drag_x
                {
                    let text_bounds = text_layout.bounds();
                    let past = if x < text_bounds.x {
                        x - text_bounds.x
                    } else {
                        (x - text_bounds.x - text_bounds.width).max(0.0)
                    };
                    let elapsed = state
                        .drag_frame
                        .map_or(0.0, |last| (*now - last).as_secs_f32().min(0.1));

                    if past != 0.0 {
                        let max_offset = (state.value.raw().min_width() + CURSOR_RIGHT_PADDING
                            - text_bounds.width)
                            .max(0.0);
                        let offset = (state.scroll_offset
                            + past.signum() * autoscroll_speed(past.abs()) * elapsed)
                            .clamp(0.0, max_offset);

                        state.drag_frame = Some(*now);
                        if offset != state.scroll_offset {
                            state.scroll_offset = offset;
                            let _ = self.drag_to(state, text_bounds, x);
                        }
                        if (past < 0.0 && offset > 0.0) || (past > 0.0 && offset < max_offset) {
                            shell.request_redraw();
                        }
                    } else {
                        state.drag_frame = None;
                    }
                }

                if let Some(focus) = &mut state.is_focused
                    && focus.is_window_focused
                {
                    if matches!(state.cursor.state(&self.value), cursor::State::Index(_)) {
                        focus.now = *now;

                        let millis_until_redraw = CURSOR_BLINK_INTERVAL_MILLIS
                            - (*now - focus.updated_at).as_millis() % CURSOR_BLINK_INTERVAL_MILLIS;

                        shell.request_redraw_at(
                            *now + Duration::from_millis(millis_until_redraw as u64),
                        );
                    }

                    shell.request_input_method(&self.input_method(state, text_layout, &self.value));
                }
            }
            _ => {}
        }

        let state = state::<Renderer>(tree);
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
        ) && state.is_focused()
            && !self.is_secure
        {
            let selection = state.cursor.selection(&self.value);
            edit::share(shell, || {
                selection.map(|(start, end)| self.value.select(start, end).to_string())
            });
        }
        state.history.follow(state.cursor);
        if state.is_focused() {
            state.measure(&self.value);
        }

        let status = if self.is_disabled {
            Status::Disabled
        } else if state.is_focused() {
            Status::Focused {
                is_hovered: cursor.is_over(layout.bounds()),
            }
        } else if cursor.is_over(layout.bounds()) {
            Status::Hovered
        } else {
            Status::Active
        };

        if let Event::Window(window::Event::RedrawRequested(_now)) = event {
            self.last_status = Some(status);
        } else if self
            .last_status
            .is_some_and(|last_status| status != last_status)
        {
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
        self.draw(tree, renderer, theme, layout, cursor, None, viewport);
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
                mouse::Interaction::Idle
            } else {
                mouse::Interaction::Text
            }
        } else {
            mouse::Interaction::default()
        }
    }
}

/// The content of the [`Icon`].
#[derive(Debug, Clone)]
pub struct Icon {
    /// The font that will be used to display the `code_point`.
    pub font: Font,
    /// The unicode code point that will be used as the icon.
    pub code_point: char,
    /// The font size of the content.
    pub size: Option<Pixels>,
    /// The spacing between the [`Icon`] and the text in a [`TextInput`].
    pub spacing: f32,
    /// The side of a [`TextInput`] where to display the [`Icon`].
    pub side: Side,
}

/// The side of a [`TextInput`].
#[derive(Debug, Clone)]
pub enum Side {
    /// The left side of a [`TextInput`].
    Left,
    /// The right side of a [`TextInput`].
    Right,
}

/// State of a [`TextInput`], including the animation used for focus border transitions.
#[derive(Debug, Clone)]
pub struct State<P: text::Paragraph> {
    value: paragraph::Plain<P>,
    placeholder: paragraph::Plain<P>,
    icon: paragraph::Plain<P>,
    is_focused: Option<Focus>,
    was_focused: bool,
    is_dragging: Option<Drag>,
    /// Where a drag's pointer is, horizontally, in layout coordinates.
    drag_x: Option<f32>,
    /// The last frame that scrolled a drag past an edge.
    drag_frame: Option<Instant>,
    is_pasting: Option<Paste>,
    preedit: Option<input_method::Preedit>,
    last_click: Option<mouse::Click>,
    cursor: Cursor,
    keyboard_modifiers: keyboard::Modifiers,
    /// Typing replaces the character after the caret.
    overwrite: bool,
    scroll_offset: f32,
    focus_anim: crate::core::Animation<bool>,
    /// The value of an uncontrolled input, kept across rebuilds.
    uncontrolled: Option<Value>,
    /// The last value a controlled input published, while the application
    /// has not seen it.
    pending: Option<Pending>,
    history: History,
    menu: edit::Menu,
    /// Bumped whenever the value's paragraph is reshaped.
    revision: u64,
    /// The byte offset of every grapheme of the paragraph's text, then its
    /// length.
    offsets: Vec<usize>,
    /// The last measured grapheme offsets of the value's paragraph, newest
    /// first, with the revision they were measured at: measuring reshapes
    /// the whole paragraph, so it happens once per edit or caret move, never
    /// per frame.
    measured: [Option<(u64, usize, f32)>; 2],
}

/// A value a controlled [`TextInput`] published, with the tracking of its
/// message.
#[derive(Debug, Clone)]
struct Pending {
    value: Value,
    tracking: shell::Tracking,
}

impl<P: text::Paragraph> Default for State<P> {
    fn default() -> Self {
        Self {
            value: paragraph::Plain::default(),
            placeholder: paragraph::Plain::default(),
            icon: paragraph::Plain::default(),
            is_focused: None,
            was_focused: false,
            is_dragging: None,
            drag_x: None,
            drag_frame: None,
            is_pasting: None,
            preedit: None,
            last_click: None,
            cursor: Cursor::default(),
            keyboard_modifiers: keyboard::Modifiers::default(),
            overwrite: false,
            scroll_offset: 0.0,
            uncontrolled: None,
            pending: None,
            history: History::default(),
            menu: edit::Menu::default(),
            revision: 0,
            offsets: vec![0],
            measured: [None; 2],
            focus_anim: Animation::new(false)
                .easing(Easing::Custom(|t| {
                    crate::animation::cubic_bezier(0.4, 0.0, 0.2, 1.0, t)
                }))
                .duration(Duration::from_millis(150)),
        }
    }
}

fn state<Renderer: text::Renderer>(tree: &mut Tree) -> &mut State<Renderer::Paragraph> {
    tree.state.downcast_mut::<State<Renderer::Paragraph>>()
}

#[derive(Debug, Clone)]
struct Focus {
    updated_at: Instant,
    now: Instant,
    is_window_focused: bool,
}

#[derive(Debug, Clone)]
enum Drag {
    Select,
    SelectWords { anchor: usize },
}

#[derive(Debug, Clone)]
enum Paste {
    Reading,
}

impl<P: text::Paragraph> State<P> {
    /// Creates a new [`State`], representing an unfocused [`TextInput`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns whether the [`TextInput`] is currently focused or not.
    pub fn is_focused(&self) -> bool {
        self.is_focused.is_some()
    }

    /// Returns the [`Cursor`] of the [`TextInput`].
    pub fn cursor(&self) -> Cursor {
        self.cursor
    }

    /// Focuses the [`TextInput`].
    pub fn focus(&mut self) {
        let now = Instant::now();

        self.is_focused = Some(Focus {
            updated_at: now,
            now,
            is_window_focused: true,
        });

        self.move_cursor_to_end();
    }

    /// Unfocuses the [`TextInput`].
    pub fn unfocus(&mut self) {
        self.is_focused = None;
    }

    /// Moves the [`Cursor`] of the [`TextInput`] to the front of the input text.
    pub fn move_cursor_to_front(&mut self) {
        self.cursor.move_to(0);
    }

    /// Moves the [`Cursor`] of the [`TextInput`] to the end of the input text.
    pub fn move_cursor_to_end(&mut self) {
        self.cursor.move_to(usize::MAX);
    }

    /// Moves the [`Cursor`] of the [`TextInput`] to an arbitrary location.
    pub fn move_cursor_to(&mut self, position: usize) {
        self.cursor.move_to(position);
    }

    /// Selects all the content of the [`TextInput`].
    pub fn select_all(&mut self) {
        self.cursor.select_range(0, usize::MAX);
    }

    /// Selects the given range of the content of the [`TextInput`].
    pub fn select_range(&mut self, start: usize, end: usize) {
        self.cursor.select_range(start, end);
    }
}

impl<P: text::Paragraph + Caret> State<P> {
    /// The offset of grapheme `index` in the value's paragraph, measured
    /// at most once per paragraph and index.
    fn caret_x(&mut self, index: usize) -> f32 {
        if let Some(x) = self.measured_x(index) {
            return x;
        }
        let x = cursor_x(&self.value, &self.offsets, index);
        self.measured = [Some((self.revision, index, x)), self.measured[0]];
        x
    }

    /// The offset of grapheme `index`, if it is measured for the current
    /// paragraph.
    fn measured_x(&self, index: usize) -> Option<f32> {
        self.measured
            .iter()
            .flatten()
            .find(|(revision, at, _)| *revision == self.revision && *at == index)
            .map(|(_, _, x)| *x)
    }

    /// Measure the edges of the caret or the selection in `value`, for the
    /// frames to read.
    fn measure(&mut self, value: &Value) {
        match self.cursor.state(value) {
            cursor::State::Index(index) => {
                if self.overwrite && index < value.len() {
                    let _ = self.caret_x(index + 1);
                }
                let _ = self.caret_x(index);
            }
            cursor::State::Selection { start, end } => {
                let _ = self.caret_x(start);
                let _ = self.caret_x(end);
            }
        }
    }

    /// Scroll just enough to show the caret, without the margin typing
    /// leaves after it: a press or a drag near the edge must not move the
    /// text under the pointer.
    fn keep_in_view(&mut self, text_bounds_width: f32, value: &Value) {
        if !self.is_focused() {
            return;
        }
        let caret = self.caret_x(self.cursor.end(value));
        let max_offset =
            (self.value.raw().min_width() + CURSOR_RIGHT_PADDING - text_bounds_width).max(0.0);
        self.scroll_offset = self
            .scroll_offset
            .clamp(caret - text_bounds_width, caret)
            .clamp(0.0, max_offset);
    }

    fn reveal_cursor(&mut self, text_bounds_width: f32, value: &Value) {
        if !self.is_focused() {
            self.scroll_offset = 0.0;
            return;
        }

        let min_width = self.value.raw().min_width();

        if min_width <= text_bounds_width {
            self.scroll_offset = 0.0;
            return;
        }

        let focus_position = match self.cursor.state(value) {
            cursor::State::Index(i) => i,
            cursor::State::Selection { end, .. } => end,
        };

        let cursor_x = self.caret_x(focus_position);
        let visible_right = self.scroll_offset + text_bounds_width;

        if cursor_x + CURSOR_RIGHT_PADDING > visible_right {
            self.scroll_offset = cursor_x + CURSOR_RIGHT_PADDING - text_bounds_width;
        } else if cursor_x < self.scroll_offset {
            self.scroll_offset = cursor_x;
        }

        let max_offset = (min_width + CURSOR_RIGHT_PADDING - text_bounds_width).max(0.0);
        self.scroll_offset = self.scroll_offset.clamp(0.0, max_offset);
    }
}

impl<P: text::Paragraph> operation::Focusable for State<P> {
    fn is_focused(&self) -> bool {
        State::is_focused(self)
    }

    fn focus(&mut self) {
        State::focus(self);
    }

    fn unfocus(&mut self) {
        State::unfocus(self);
    }
}

impl<P: text::Paragraph> operation::TextInput for State<P> {
    fn text(&self) -> text::Fragment<'_> {
        if self.value.content().is_empty() {
            self.placeholder.content().into()
        } else {
            self.value.content().into()
        }
    }

    fn move_cursor_to_front(&mut self) {
        State::move_cursor_to_front(self);
    }

    fn move_cursor_to_end(&mut self) {
        State::move_cursor_to_end(self);
    }

    fn move_cursor_to(&mut self, position: text::Position) {
        let position = grapheme_index(self.value.content(), position);

        State::move_cursor_to(self, position);
    }

    fn select_all(&mut self) {
        State::select_all(self);
    }

    fn select_range(&mut self, start: text::Position, end: text::Position) {
        let start = grapheme_index(self.value.content(), start);
        let end = grapheme_index(self.value.content(), end);

        State::select_range(self, start, end);
    }
}

/// Converts a [`text::Position`] in the given single-line `text` into the
/// index of the grapheme it falls on.
fn grapheme_index(text: &str, position: text::Position) -> usize {
    unicode_segmentation::UnicodeSegmentation::grapheme_indices(text, true)
        .take_while(|(start, _)| *start < position.index)
        .count()
}

fn offset<P: text::Paragraph>(_text_bounds: Rectangle, _value: &Value, state: &State<P>) -> f32 {
    if state.is_focused() {
        state.scroll_offset
    } else {
        0.0
    }
}

/// The horizontal distance from the start of the `paragraph` to the
/// grapheme at `cursor_index`, from the paragraph's own layout. `offsets`
/// are where the graphemes of its text start.
fn cursor_x<P: text::Paragraph + Caret>(
    paragraph: &paragraph::Plain<P>,
    offsets: &[usize],
    cursor_index: usize,
) -> f32 {
    if cursor_index == 0 || paragraph.content().is_empty() {
        return 0.0;
    }

    let offset = offsets
        .get(cursor_index)
        .copied()
        .unwrap_or(paragraph.content().len());

    paragraph.raw().caret_x(offset)
}

const CURSOR_RIGHT_PADDING: f32 = 5.0;

/// How fast a drag held `past` pixels beyond an edge scrolls the text, in
/// pixels per second: faster the farther the pointer goes.
fn autoscroll_speed(past: f32) -> f32 {
    (past * 12.0).clamp(120.0, 2400.0)
}

/// Computes the position of the text cursor at the given X coordinate of
/// a [`TextInput`].
fn find_cursor_position<P: text::Paragraph>(
    text_bounds: Rectangle,
    value: &Value,
    state: &State<P>,
    x: f32,
) -> Option<usize> {
    let offset = offset(text_bounds, value, state);
    let value = value.as_str();

    let char_offset = state
        .value
        .raw()
        .hit_test(Point::new(x + offset, text_bounds.height / 2.0))
        .map(|hit| hit.index)?;

    Some(
        unicode_segmentation::UnicodeSegmentation::graphemes(
            &value[..char_offset.min(value.len())],
            true,
        )
        .count(),
    )
}

fn replace_paragraph<Renderer>(
    renderer: &Renderer,
    state: &mut State<Renderer::Paragraph>,
    text_layout: Layout,
    value: &Value,
    font: Option<Font>,
    text_size: Option<Pixels>,
    line_height: Option<text::LineHeight>,
) where
    Renderer: text::Renderer,
    Renderer::Paragraph: Caret,
{
    let font = font.unwrap_or_else(|| renderer.font());
    let text_size = text_size.unwrap_or_else(|| renderer.text_size());
    let line_height = line_height.unwrap_or_else(|| renderer.line_height());

    let text_bounds = text_layout.bounds();

    state.revision = state.revision.wrapping_add(1);
    state.offsets.clear();
    state.offsets.extend_from_slice(value.offsets());
    state.value = paragraph::Plain::new(Text {
        font,
        line_height,
        content: value.to_string(),
        bounds: Size::new(f32::INFINITY, text_bounds.height),
        size: text_size,
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Center,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::None,
        ellipsis: text::Ellipsis::default(),
        // Subsequent events can use this paragraph before the next layout.
        letter_spacing: state.value.raw().letter_spacing(),
        font_features: state.value.raw().font_features().to_vec(),
        font_variations: Vec::new(),
        hint_factor: renderer.hint_factor(),
        weight: None,
    });
}

const CURSOR_BLINK_INTERVAL_MILLIS: u128 = 500;

/// The possible status of a [`TextInput`].
/// **Deviation from upstream sweeten/iced**: `Status` is re-exported from
/// `icedcn_core` so the whole crate (theme + widget + wrapper) speaks one
/// canonical type. Otherwise we'd carry an extra `widget::Status ↔
/// core::Status` conversion at every Catalog call. Variants match upstream
/// 1:1 so the rest of this file's pattern matches keep working.
pub use icedcn_core::theme::text_input::Status;

/// A ring of `width` pixels painted behind the text field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    /// Halo color (already alpha-resolved by the catalog).
    pub color: Color,
    /// Halo thickness in pixels.
    pub width: f32,
}

/// The appearance of a text input.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    /// The [`Background`] of the text input.
    pub background: Background,
    /// The [`Border`] of the text input.
    pub border: Border,
    /// The [`Color`] of the icon of the text input.
    pub icon: Color,
    /// The [`Color`] of the placeholder of the text input.
    pub placeholder: Color,
    /// The [`Color`] of the value of the text input.
    pub value: Color,
    /// The [`Color`] of the selection of the text input.
    pub selection: Color,
    /// Optional ring painted around the text field.
    pub ring: Option<Ring>,
}

/// The theme catalog of a [`TextInput`].
pub trait Catalog: Sized {
    /// The item class of the [`Catalog`].
    type Class<'a>;

    /// The default class produced by the [`Catalog`].
    fn default<'a>() -> Self::Class<'a>;

    /// The [`Style`] of a class with the given status.
    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style;

    /// The background and glyph colors for a selected range.
    fn selection_colors(&self, style: &Style) -> (Color, Color) {
        (style.selection, style.value)
    }
}

/// A styling function for a [`TextInput`].
///
/// This is just a boxed closure: `Fn(&Theme, Status) -> Style`.
pub type StyleFn<'a, Theme> = Box<dyn Fn(&Theme, Status) -> Style + 'a>;

impl Catalog for Theme {
    type Class<'a> = StyleFn<'a, Self>;

    fn default<'a>() -> Self::Class<'a> {
        Box::new(default)
    }

    fn style(&self, class: &Self::Class<'_>, status: Status) -> Style {
        class(self, status)
    }
}

/// The default style of a [`TextInput`].
pub fn default(theme: &Theme, status: Status) -> Style {
    let palette = theme.palette();

    let active = Style {
        background: Background::Color(palette.background.base.color),
        border: Border {
            radius: 2.0.into(),
            width: 1.0,
            color: palette.background.strong.color,
        },
        icon: palette.background.weak.text,
        placeholder: palette.secondary.base.color,
        value: palette.background.base.text,
        selection: palette.primary.weak.color,
        ring: None,
    };

    match status {
        Status::Active => active,
        Status::Hovered => Style {
            border: Border {
                color: palette.background.base.text,
                ..active.border
            },
            ..active
        },
        Status::Focused { .. } => Style {
            border: Border {
                color: palette.primary.strong.color,
                ..active.border
            },
            ..active
        },
        Status::Disabled => Style {
            background: Background::Color(palette.background.weak.color),
            value: active.placeholder,
            placeholder: palette.background.strongest.color,
            ..active
        },
    }
}

fn alignment_offset(
    text_bounds_width: f32,
    text_min_width: f32,
    alignment: alignment::Horizontal,
) -> f32 {
    if text_min_width > text_bounds_width {
        0.0
    } else {
        match alignment {
            alignment::Horizontal::Left => 0.0,
            alignment::Horizontal::Center => (text_bounds_width - text_min_width) / 2.0,
            alignment::Horizontal::Right => text_bounds_width - text_min_width,
        }
    }
}

pub use crate::operation::{focus_next, focus_previous};
