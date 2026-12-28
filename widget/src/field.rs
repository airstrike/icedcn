//! Field component
//!
//! A labeled input with description, error, horizontal and responsive layouts.
//! The module also provides grouped controls, fieldsets, legends and actions.
//!
//! # Example
//!
//! ```ignore
//! use icedcn::widget::{checkbox, field, input, text};
//!
//! // Terse — strings auto-style with the matching typography helper
//! // (`text::label`, `text::muted`, `text::error`).
//! field::field(input("Username").value(&value).on_input(Message::Changed))
//!     .label("Username")
//!     .description("Choose a unique username for your account.");
//!
//! // Explicit — pass any pre-styled `Text` (or `View`) through unchanged.
//! field::field(input("Email").value(&value).on_input(Message::Changed))
//!     .label(text::label("Email"))
//!     .error(text::error("This email is already taken."));
//!
//! // Horizontal card — checkbox with label + description in a bordered card.
//! // Pressing the label toggles the checkbox; the card tints while it is
//! // checked.
//! field::field(checkbox().default_checked(true))
//!     .orientation(field::Orientation::Horizontal)
//!     .label("Enable notifications")
//!     .description("You can enable or disable notifications at any time.")
//!     .card();
//! ```
//!
//! # Label and control
//!
//! Pressing the label activates the control through the [`control`](crate::operation::control)
//! operations. A checkbox, switch, radio, or toggle updates its selection and a text input
//! receives focus.
//!
//! # View order — Vertical (default)
//!
//! The field stacks present slots in a column with eight pixels between them.
//!
//! 1. `label`
//! 2. `content` (the input widget)
//! 3. `description`
//! 4. `error`
//!
//! # View order — Horizontal
//!
//! The control sits on the left. The label, description, and error stack to its right, with two
//! pixels between text elements and eight pixels between the column and control.
//!
//! Slots are independently optional; missing slots collapse out of the
//! column entirely (no empty rows). Composition follows the same
//! conditional-push pattern `alert::Alert` uses for its title/description
//! pair.

use crate::text;
use iced_widget::Widget;
pub mod widget;

use iced_core::Length;
use iced_core::Length::Fill;
use iced_core::Widget as _;
use iced_widget::Renderer;
use icedcn_core::Padding;
use icedcn_core::Theme;
use icedcn_core::theme::field::Card;
use icedcn_core::theme::field::CardActive;

use crate::column::Column;
use crate::compose::{Compose, Inherited, View};
use crate::signal::{self, Press};

// Re-export the crate-root [`icedcn::Orientation`] (and its bare variants)
// at this module path. The underlying type is shared across widgets — a
// `field::Orientation` value and a `button::group::Orientation` value are
// the SAME enum, so callers can build `use icedcn::{Vertical, Horizontal};`
// once and feed into every `.orientation()` builder via `impl Into`.
//
// Fields default to a vertical layout. Use a horizontal layout for a label beside a compact
// control.
pub use icedcn_core::Horizontal;
pub use icedcn_core::Orientation;
pub use icedcn_core::Vertical;

/// A labeled control with optional description, error and card chrome.
///
/// Shape: `transformation-method` (per the OPAQUE guide) — the constructor
/// is born from the inner content widget; builder methods carry forward state;
/// `compose` consumes `self` into the final layout.
pub struct Field<W, L = &'static str, D = &'static str, E = String> {
    label: Option<L>,
    content: W,
    description: Option<D>,
    error: Option<E>,
    orientation: Orientation,
    responsive: bool,
    control_last: bool,
    description_above: bool,
    spacing: f32,
    disabled: bool,
    card: Option<Padding>,
    width: Option<Length>,
}

/// A full-width vertical group of fields.
pub struct Group<W> {
    children: Vec<W>,
    spacing: f32,
    width: Length,
}

/// Create a [`Field`] wrapping the given input content.
///
/// The input widget is the only required argument. Add a label,
/// description, or error message via the builder methods.
pub fn field<W>(content: W) -> Field<W> {
    Field {
        label: None,
        content,
        description: None,
        error: None,
        orientation: Orientation::Vertical,
        responsive: false,
        control_last: false,
        description_above: false,
        spacing: 8.,
        disabled: false,
        card: None,
        width: None,
    }
}

/// Create a [`Group`] wrapping related fields.
pub fn group<W>(children: impl IntoIterator<Item = W>) -> Group<W> {
    Group {
        children: children.into_iter().collect(),
        spacing: 20.0,
        width: Length::Fill,
    }
}

/// Combine children of different types in one group.
#[doc(hidden)]
#[macro_export]
macro_rules! __field_group {
    () => { $crate::field::group::<$crate::View<'_, _>>([]) };
    ($($child:expr),+ $(,)?) => {
        $crate::field::group([$($crate::View::from($child)),+])
    };
}
pub use crate::__field_group as group;

/// Combine children of different types in one actions.
#[doc(hidden)]
#[macro_export]
macro_rules! __field_actions {
    () => { $crate::field::actions::<$crate::View<'_, _>>([]) };
    ($($child:expr),+ $(,)?) => {
        $crate::field::actions([$($crate::View::from($child)),+])
    };
}
pub use crate::__field_actions as actions;

/// A medium-weight field label with the same line height as a plain string passed to `.label()`.
pub fn label<'a>(content: impl iced_core::text::IntoFragment<'a>) -> crate::text::Text<'a> {
    crate::text::label(content).line_height(text::leading::SNUG)
}

/// The larger heading used by the default FieldLegend. Use `text::label`
/// for Nova's smaller label variant.
pub fn legend<'a>(label: impl iced_core::text::IntoFragment<'a>) -> crate::text::Text<'a> {
    crate::text::p(label).medium()
}

/// A fieldset with its legend, optional description and related controls.
pub fn set<'a, Message: 'a>(
    legend: impl Into<View<'a, Message>>,
    description: Option<&'a str>,
    controls: impl Into<View<'a, Message>>,
) -> Column<View<'a, Message>> {
    let mut header = Column::with_children([legend.into()]);
    if let Some(description) = description {
        header = header.push(
            crate::text::muted(description)
                .line_height(text::leading::NORMAL)
                .into(),
        );
    }
    Column::with_children([header.into(), controls.into()])
        .spacing(16)
        .width(Fill)
}

/// Lay out field actions vertically on narrow surfaces and in a row from 28rem.
pub fn actions<W>(children: impl IntoIterator<Item = W>) -> Column<W> {
    Column::with_children(children)
        .spacing(8)
        .width(Fill)
        .row_at(448.)
        .stretch()
}

impl<W, L, D, E> Field<W, L, D, E> {
    /// Set the field label. Plain strings auto-style as `text::label`
    /// (`text-sm font-medium`); pre-styled `Text` or `View` values
    /// pass through unchanged.
    pub fn label<U>(self, label: U) -> Field<W, U, D, E> {
        Field {
            label: Some(label),
            content: self.content,
            description: self.description,
            error: self.error,
            orientation: self.orientation,
            responsive: self.responsive,
            control_last: self.control_last,
            description_above: self.description_above,
            spacing: self.spacing,
            disabled: self.disabled,
            card: self.card,
            width: self.width,
        }
    }

    /// Set the field description. Plain strings auto-style as `text::muted`
    /// (`text-sm text-muted-foreground`); pre-styled values pass through.
    pub fn description<U>(self, description: U) -> Field<W, L, U, E> {
        Field {
            label: self.label,
            content: self.content,
            description: Some(description),
            error: self.error,
            orientation: self.orientation,
            responsive: self.responsive,
            control_last: self.control_last,
            description_above: self.description_above,
            spacing: self.spacing,
            disabled: self.disabled,
            card: self.card,
            width: self.width,
        }
    }

    /// Set the field error message. Plain strings auto-style as
    /// `text::error` (`text-sm text-destructive`); pre-styled values pass
    /// through.
    ///
    /// Note: presence of an error message does NOT auto-style the inner
    /// content widget as invalid — iced has no context system for that
    /// propagation. Callers wire invalid styling on the input separately
    /// (e.g. `input(...).style(theme::text_input::Invalid)`).
    pub fn error<U>(self, error: U) -> Field<W, L, D, U> {
        self.error_maybe(Some(error))
    }

    /// Show a validation error only when one is present.
    pub fn error_maybe<U>(self, error: Option<U>) -> Field<W, L, D, U> {
        Field {
            label: self.label,
            content: self.content,
            description: self.description,
            error,
            orientation: self.orientation,
            responsive: self.responsive,
            control_last: self.control_last,
            description_above: self.description_above,
            spacing: self.spacing,
            disabled: self.disabled,
            card: self.card,
            width: self.width,
        }
    }

    /// Set the layout orientation.
    ///
    /// [`Orientation::Vertical`] (default): label → content → description →
    /// error stacked in a Column with 8px gap.
    ///
    /// [`Orientation::Horizontal`]: content on the left, FieldContent column
    /// (label / description / error at 2px gap) on the right, in a Row with
    /// 8px gap.
    pub fn orientation(mut self, orientation: impl Into<Orientation>) -> Self {
        self.orientation = orientation.into();
        self
    }

    /// Stack field content on narrow surfaces. At Nova’s 28rem container
    /// breakpoint the label and description share a row with the control.
    pub fn responsive(mut self) -> Self {
        self.responsive = true;
        self
    }

    /// Place the control after its label and description in a horizontal field.
    pub fn control_last(mut self) -> Self {
        self.control_last = true;
        self
    }

    /// Place the description between the label and control in a vertical field.
    pub fn description_above(mut self) -> Self {
        self.description_above = true;
        self
    }

    /// Set the gap between the field's control and its label or descriptions.
    /// Defaults to eight logical pixels.
    pub fn spacing(mut self, spacing: impl Into<iced_core::Pixels>) -> Self {
        self.spacing = spacing.into().0;
        self
    }

    /// Disable the field's control and its descendants.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Wrap the field in a rounded card with a one-pixel border and ten pixels of padding. The
    /// card reads its control’s checked state with a [`control`](crate::operation::control)
    /// operation and tints its border and background while checked.
    pub fn card(self) -> Self {
        self.card_with_padding(Padding::P2_5)
    }

    /// Wrap the field in a card with custom padding inside the one-pixel border.
    /// For example, `[7, 10]` keeps a 16-pixel control 32 pixels tall while
    /// allowing the card to grow with a wrapped label or description.
    pub fn card_with_padding(mut self, padding: impl Into<Padding>) -> Self {
        self.card = Some(padding.into());
        self
    }

    /// Set the field's outer width. Applied to the final rendered element so
    /// callers don't need to wrap a single Field in a `column![field].width(N)`
    /// just to constrain its width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = Some(width.into());
        self
    }
}

impl<W> Group<W> {
    /// Set the group gap in logical pixels.
    pub fn spacing(mut self, spacing: impl Into<iced_core::Pixels>) -> Self {
        self.spacing = spacing.into().0;
        self
    }

    /// Set the group width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

crate::compose::from_list!(Group {
    children,
    spacing,
    width
});

impl<'a, Message: 'a> Compose<Message> for Group<View<'a, Message>> {
    fn inherit(&mut self, from: &Inherited) {
        for child in &mut self.children {
            child.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let Group {
            children,
            spacing,
            width,
        } = *self;

        let elements: Vec<iced_core::Element<'a, Message, Theme, Renderer>> =
            children.into_iter().map(View::compose).collect();

        iced_widget::Column::with_children(elements)
            .spacing(spacing)
            .width(width)
            .boxed()
    }
}

crate::compose::from_slots!([
    W: Into<View<'a, Message>>,
    L: IntoLabel<'a, Message>,
    D: IntoDescription<'a, Message>,
    E: IntoError<'a, Message>; Clone
] Field<W, L, D, E>, |widget| Field {
        label: widget.label.map(IntoLabel::into_label),
        content: widget.content.into(),
        description: widget.description.map(IntoDescription::into_description),
        error: widget.error.map(IntoError::into_error),
        orientation: widget.orientation,
        responsive: widget.responsive,
        control_last: widget.control_last,
        description_above: widget.description_above,
        spacing: widget.spacing,
        disabled: widget.disabled,
        card: widget.card,
        width: widget.width,
});

impl<'a, Message: Clone + 'a> Compose<Message>
    for Field<View<'a, Message>, View<'a, Message>, View<'a, Message>, View<'a, Message>>
{
    fn inherit(&mut self, from: &Inherited) {
        self.content.inherit(from);
        for slot in [&mut self.label, &mut self.description, &mut self.error]
            .into_iter()
            .flatten()
        {
            slot.inherit(from);
        }
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
    {
        let mut contents = *self;
        if contents.disabled {
            contents.inherit(&Inherited::default().with_disabled(true));
        }
        let Field {
            label,
            content,
            description,
            error,
            orientation,
            responsive,
            control_last,
            description_above,
            spacing,
            card,
            width,
            ..
        } = contents;

        // Pressing the label activates the control. For a card, the entire field acts as the
        // label.
        let label = label.map(
            |label| -> iced_core::Element<'a, Message, Theme, Renderer> {
                if card.is_some() {
                    label.compose()
                } else {
                    signal::marker(label.compose(), widget::Label, Press::Any).into()
                }
            },
        );

        // Build the inner layout depending on orientation.
        let inner: iced_core::Element<'a, Message, Theme, Renderer> = if responsive {
            let mut heading = Column::new().spacing(2).width(Fill);
            if let Some(label) = label {
                heading = heading.push(label.into());
            }
            if let Some(description) = description {
                heading = heading.push(description);
            }
            let content = content.compose();
            let width = match content.size().width {
                fixed @ Length::Fixed(_) => fixed,
                _ => Fill,
            };
            let mut controls = Column::with_children([content.into()])
                .spacing(2)
                .width(width)
                .stretch();
            if let Some(error) = error {
                controls = controls.push(error);
            }
            crate::column![heading, controls]
                .spacing(spacing)
                .width(Fill)
                .row_at(448.)
                .stretch()
                .into()
        } else {
            match orientation {
                Orientation::Vertical => {
                    let mut col = iced_widget::Column::new().spacing(spacing);
                    let mut description = description.map(View::compose);
                    if description_above && let Some(above) = description.take() {
                        // A description immediately before the final control sits
                        // four pixels closer to its label.
                        let gap = if error.is_none() {
                            (spacing - 4.).max(0.)
                        } else {
                            spacing
                        };
                        let heading = iced_widget::Column::with_children(label)
                            .spacing(gap)
                            .push(above);
                        col = col.push(heading.boxed());
                    } else if let Some(label) = label {
                        col = col.push(label);
                    }
                    col = col.push(content.compose());
                    if let Some(below) = description {
                        col = col.push(below);
                    }
                    if let Some(error) = error {
                        col = col.push(error.compose());
                    }
                    col.boxed()
                }
                Orientation::Horizontal => {
                    // Center a single label beside its control. Align a stack of text to the
                    // top of the control.
                    let has_right = label.is_some() || description.is_some() || error.is_some();
                    if has_right {
                        let has_field_content = description.is_some() || error.is_some();
                        let align = if has_field_content {
                            iced_core::Alignment::Start
                        } else {
                            iced_core::Alignment::Center
                        };

                        let content_element = content.compose();
                        let mut right = iced_widget::Column::new().spacing(2);
                        if let Some(label) = label {
                            right = right.push(label);
                        }
                        if let Some(description) = description {
                            right = right.push(description.compose());
                        }
                        if let Some(error) = error {
                            right = right.push(error.compose());
                        }
                        let row = iced_widget::Row::new().spacing(spacing).align_y(align);
                        if control_last {
                            let right = if card.is_some() || width.is_some() {
                                right.width(Fill)
                            } else {
                                right
                            };
                            row.push(right.boxed()).push(content_element).boxed()
                        } else {
                            row.push(content_element).push(right.boxed()).boxed()
                        }
                    } else {
                        // No right-hand content — just content on its own in a row.
                        iced_widget::Row::new()
                            .spacing(spacing)
                            .align_y(iced_core::Alignment::Center)
                            .push(content.compose())
                            .boxed()
                    }
                }
            }
        };

        let field = widget::Field::new(inner);
        let field: iced_core::Element<'a, Message, Theme, Renderer> = if let Some(padding) = card {
            field.card(Card.into(), CardActive.into(), padding).into()
        } else {
            field.into()
        };

        // Optionally apply the outer width via a thin container wrapper.
        // Cheaper than threading width through every layout branch (Row, Column,
        // AnimatedCard, mouse_area), and matches the convention of similar
        // wrapper widgets.
        match width {
            Some(w) => iced_widget::container(field).width(w).boxed(),
            None => field,
        }
    }
}

// ---------------------------------------------------------------------------
// Hybrid string / pre-styled intermediary traits
//
// Each slot accepts either a plain string (auto-styled with the matching
// typography helper) or a pre-styled `Text<'a>` / `View<'a, Message>`.
// Implemented as three separate marker traits — one per slot — with concrete
// impls per acceptable input type. No blanket `impl<T: Into<View>>`,
// because that would conflict with the auto-styling impls on `&str` /
// `String` (a string is `Into<View>` via the bare-text path that
// skips the typography helper).
//
// Trait names are deliberately `IntoLabel` / `IntoDescription` / `IntoError`
// — NOT `IntoFieldLabel` / `IntoFieldDescription` / `IntoFieldError` — so
// the module path (`field::IntoLabel`) carries the "field" disambiguation
// per the project's "no composite names" rule.
// ---------------------------------------------------------------------------

/// Convert a value into a [`Field`] label slot. Plain strings are auto-styled
/// as `text::label`; pre-styled `Text` / `View` values pass through.
pub trait IntoLabel<'a, Message> {
    fn into_label(self) -> View<'a, Message>;
}

impl<'a, 's: 'a, Message: 'a> IntoLabel<'a, Message> for &'s str {
    fn into_label(self) -> View<'a, Message> {
        label(self).into()
    }
}

impl<'a, Message: 'a> IntoLabel<'a, Message> for String {
    fn into_label(self) -> View<'a, Message> {
        label(self).into()
    }
}

impl<'a, Message: 'a> IntoLabel<'a, Message> for crate::text::Text<'a> {
    fn into_label(self) -> View<'a, Message> {
        self.into()
    }
}

impl<'a, Message: 'a> IntoLabel<'a, Message> for View<'a, Message> {
    fn into_label(self) -> View<'a, Message> {
        self
    }
}

/// Convert a value into a [`Field`] description slot. Plain strings are
/// auto-styled as `text::muted`; pre-styled values pass through.
pub trait IntoDescription<'a, Message> {
    fn into_description(self) -> View<'a, Message>;
}

impl<'a, 's: 'a, Message: 'a> IntoDescription<'a, Message> for &'s str {
    fn into_description(self) -> View<'a, Message> {
        crate::text::muted(self)
            .line_height(text::leading::NORMAL)
            .into()
    }
}

impl<'a, Message: 'a> IntoDescription<'a, Message> for String {
    fn into_description(self) -> View<'a, Message> {
        crate::text::muted(self)
            .line_height(text::leading::NORMAL)
            .into()
    }
}

impl<'a, Message: 'a> IntoDescription<'a, Message> for crate::text::Text<'a> {
    fn into_description(self) -> View<'a, Message> {
        self.into()
    }
}

impl<'a, Message: 'a> IntoDescription<'a, Message> for View<'a, Message> {
    fn into_description(self) -> View<'a, Message> {
        self
    }
}

/// Convert a value into a [`Field`] error slot. Plain strings are
/// auto-styled as `text::error`; pre-styled values pass through.
pub trait IntoError<'a, Message> {
    fn into_error(self) -> View<'a, Message>;
}

impl<'a, 's: 'a, Message: 'a> IntoError<'a, Message> for &'s str {
    fn into_error(self) -> View<'a, Message> {
        crate::text::error(self).into()
    }
}

impl<'a, Message: 'a> IntoError<'a, Message> for String {
    fn into_error(self) -> View<'a, Message> {
        crate::text::error(self).into()
    }
}

impl<'a, Message: 'a> IntoError<'a, Message> for crate::text::Text<'a> {
    fn into_error(self) -> View<'a, Message> {
        self.into()
    }
}

impl<'a, Message: 'a> IntoError<'a, Message> for View<'a, Message> {
    fn into_error(self) -> View<'a, Message> {
        self
    }
}

#[cfg(test)]
mod tests {
    //! Composition-shape coverage for the alert-style builder loop.
    //!
    //! These tests inspect the builder fields BEFORE `compose` runs —
    //! once an iced widget is produced, the slot identities are erased.
    //! Asserting on the `Option<View>` shape here proves the conditional-
    //! push pattern in `compose` won't try to render empty slots.

    use crate::field;

    #[test]
    fn empty_field_has_no_slots() {
        let f = field::field("content");
        assert!(f.label.is_none(), "empty field must have no label");
        assert!(
            f.description.is_none(),
            "empty field must have no description"
        );
        assert!(f.error.is_none(), "empty field must have no error");
    }

    #[test]
    fn label_only_populates_label_slot() {
        let f = field::field("content").label("My Label");
        assert!(f.label.is_some(), "label() must populate the label slot");
        assert!(f.description.is_none());
        assert!(f.error.is_none());
    }

    #[test]
    fn description_only_populates_description_slot() {
        let f = field::field("content").description("Helper text");
        assert!(f.label.is_none());
        assert!(
            f.description.is_some(),
            "description() must populate the description slot"
        );
        assert!(f.error.is_none());
    }

    #[test]
    fn error_only_populates_error_slot() {
        let f = field::field("content").error("Bad input");
        assert!(f.label.is_none());
        assert!(f.description.is_none());
        assert!(f.error.is_some(), "error() must populate the error slot");
    }

    #[test]
    fn full_field_populates_all_slots() {
        let f = field::field("content")
            .label("Email")
            .description("We'll never share your email.")
            .error("Invalid email");
        assert!(f.label.is_some());
        assert!(f.description.is_some());
        assert!(f.error.is_some());
    }

    /// Pre-styled `Text` values pass through the intermediary trait
    /// without re-wrapping. The terse `&str` arm and the explicit
    /// `text::label(...)` arm both produce a populated slot — what
    /// matters is that both compile and produce `Some(_)`.
    #[test]
    fn pre_styled_text_passes_through() {
        let f = field::field("content")
            .label(crate::text::label("Pre-styled label"))
            .description(crate::text::muted("Pre-styled description"))
            .error(crate::text::error("Pre-styled error"));
        assert!(f.label.is_some());
        assert!(f.description.is_some());
        assert!(f.error.is_some());
    }

    /// `String` (owned) is accepted alongside `&str`. Confirms the
    /// intermediary trait covers both string-shape inputs.
    #[test]
    fn owned_string_arm() {
        let label = String::from("Owned label");
        let description = String::from("Owned description");
        let error = String::from("Owned error");
        let f = field::field("content")
            .label(label)
            .description(description)
            .error(error);
        assert!(f.label.is_some());
        assert!(f.description.is_some());
        assert!(f.error.is_some());
    }

    #[test]
    fn group_defaults_to_field_group_spacing() {
        let g = field::group([field::field("First"), field::field("Second")]);

        assert_eq!(g.spacing, 20.0);
        assert_eq!(g.width, iced_core::Length::Fill);
    }

    /// Horizontal orientation is the default-opposite — builder field
    /// tracks what was set.
    #[test]
    fn horizontal_orientation_is_set() {
        let f = field::field("content")
            .orientation(field::Orientation::Horizontal)
            .label("Label")
            .description("Desc");
        assert_eq!(f.orientation, field::Orientation::Horizontal);
        assert!(f.label.is_some());
        assert!(f.description.is_some());
        assert!(f.card.is_none(), "no card set by default");
    }

    #[test]
    fn card_is_set() {
        let f = field::field("content").card();
        assert_eq!(f.card, Some(icedcn_core::Padding::all(10.0)));
    }
}
