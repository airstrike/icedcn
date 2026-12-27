//! Composition: the [`Compose`] trait, the type-erased [`View`] and the
//! [`Inherited`] props a parent cascades into its children.
//!
//! A parent can store a concrete child or use a [`View`] to mix different
//! child types. It calls [`Compose::inherit`] before [`Compose::compose`] so
//! `button!["Fork", icon]` can size its text and icon from the button's [`Size`].
//!
//! Widgets join a [`View`] through individual `From` implementations. The
//! stock iced widgets supported directly are listed below. Others can join
//! through their [`Element`] (`.boxed()`). A blanket conversion for iced
//! widgets would turn `&str` into raw iced text and bypass inheritance.
//! A blanket conversion for [`Compose`] would conflict with the identity
//! conversion for [`View`].

use crate::Size;
use crate::Weight;
use crate::button::group::Join;
use crate::text::Text;
use iced_core::Element;
use iced_core::alignment::Horizontal;
use iced_core::text::LineHeight;
use iced_widget::{Renderer, Widget};
use icedcn_core::Theme;

/// The props a parent cascades to its descendants, like inherited CSS.
///
/// An explicit setting on a child always wins over an inherited one, so a
/// child keeps the first value it receives for each field and ignores the
/// rest. `disabled` is the exception: a disabled ancestor disables every
/// descendant, like a disabled `<fieldset>`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Inherited {
    code_actions: Option<crate::code_block::Placement>,
    card_spacing: Option<f32>,
    card_title_size: Option<f32>,
    card_gap: Option<f32>,
    join: Option<Join>,
    size: Option<Size>,
    text_size: Option<Size>,
    weight: Option<Weight>,
    line_height: Option<LineHeight>,
    font: Option<iced_core::Font>,
    disabled: bool,
    selectable: Option<bool>,
    conversation_alignment: Option<Horizontal>,
}

impl Inherited {
    pub(crate) fn with_code_actions(mut self, value: crate::code_block::Placement) -> Self {
        self.code_actions = Some(value);
        self
    }

    pub(crate) fn code_actions(&self) -> Option<crate::code_block::Placement> {
        self.code_actions
    }

    /// Card section inset and title size, scoped by the nearest Card root.
    pub fn with_card(mut self, spacing: f32, title_size: f32) -> Self {
        self.card_spacing = Some(spacing);
        self.card_title_size = Some(title_size);
        self.card_gap = Some(spacing);
        self
    }

    /// The nearest Card root's section inset.
    pub fn card_spacing(&self) -> Option<f32> {
        self.card_spacing
    }

    /// The nearest Card root's title size.
    pub fn card_title_size(&self) -> Option<f32> {
        self.card_title_size
    }

    /// Gap for the Card root's first column, consumed before its descendants.
    pub fn card_gap(&self) -> Option<f32> {
        self.card_gap
    }

    /// Override only the outer Card column's gap.
    pub fn with_card_gap(mut self, gap: f32) -> Self {
        self.card_gap = Some(gap);
        self
    }

    /// Keep section context without applying the root gap to inner layouts.
    pub fn without_card_gap(mut self) -> Self {
        self.card_gap = None;
        self
    }

    /// Geometry consumed by the direct child control surface.
    pub(crate) fn with_join(mut self, join: Join) -> Self {
        self.join = Some(join);
        self
    }
    pub(crate) fn join(&self) -> Option<Join> {
        self.join
    }
    pub(crate) fn without_join(mut self) -> Self {
        self.join = None;
        self
    }

    /// Cascade a [`Size`] (text size, control height). A size with a
    /// leading (a `text-*` step) replaces the inherited line height, so
    /// call [`with_line_height`](Self::with_line_height) after it.
    pub fn with_size(mut self, size: impl Into<Size>) -> Self {
        let size = size.into();
        if size.leading().is_some() {
            self.line_height = None;
        }
        self.size = Some(size);
        self
    }

    /// Cascade typography without changing a child control's density or icon geometry.
    pub fn with_text_size(mut self, size: impl Into<Size>) -> Self {
        let size = size.into();
        if size.leading().is_some() {
            self.line_height = None;
        }
        self.text_size = Some(size);
        self
    }

    /// Cascade a font [`Weight`].
    pub fn with_weight(mut self, weight: impl Into<Weight>) -> Self {
        self.weight = Some(weight.into());
        self
    }

    /// Cascade a line height, like a `leading-*` utility: a
    /// [`LineHeight::Relative`] ratio (`leading-snug`) scales by each
    /// descendant's own size, a [`Pixels`](iced_core::Pixels) length
    /// (`leading-5` is `Pixels(20.0)`) inherits as is. It wins over the
    /// leading of [`with_size`](Self::with_size).
    pub fn with_line_height(mut self, line_height: impl Into<LineHeight>) -> Self {
        self.line_height = Some(line_height.into());
        self
    }

    /// Cascade a font family, like a `font-mono` ancestor.
    pub fn with_font(mut self, font: impl Into<iced_core::Font>) -> Self {
        self.font = Some(font.into());
        self
    }

    /// The cascaded font, if any.
    pub fn font(&self) -> Option<iced_core::Font> {
        self.font
    }

    /// Set the default text selectability for descendants.
    pub fn with_selectable(mut self, selectable: bool) -> Self {
        self.selectable = Some(selectable);
        self
    }

    /// The inherited text selectability, when set by an ancestor.
    pub fn selectable(&self) -> Option<bool> {
        self.selectable
    }

    /// Cascade the disabled state.
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The cascaded size, if any.
    pub fn size(&self) -> Option<Size> {
        self.size
    }

    pub(crate) fn explicit_text_size(&self) -> Option<Size> {
        self.text_size
    }

    /// Typography inherited by plain and rich text, including a control's default.
    pub fn text_size(&self) -> Option<Size> {
        self.text_size.or(self.size)
    }

    /// The cascaded font weight, if any.
    pub fn weight(&self) -> Option<Weight> {
        self.weight
    }

    /// The cascaded line height: the explicit one, else the leading of the
    /// cascaded `text-*` [`Size`].
    pub fn line_height(&self) -> Option<LineHeight> {
        self.line_height
            .or(self
                .text_size
                .and_then(Size::leading)
                .map(LineHeight::Relative))
            .or(self.size.and_then(Size::leading).map(LineHeight::Relative))
    }

    /// Whether an ancestor is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Sender alignment inherited by conversational surfaces inside a message.
    pub fn with_conversation_alignment(mut self, align: Horizontal) -> Self {
        self.conversation_alignment = Some(align);
        self
    }

    pub fn conversation_alignment(&self) -> Option<Horizontal> {
        self.conversation_alignment
    }

    /// Fill the fields `self` leaves unset from `fallback`. `self` wins,
    /// `disabled` is the union of both.
    pub fn or(self, fallback: Inherited) -> Inherited {
        Inherited {
            code_actions: self.code_actions.or(fallback.code_actions),
            card_spacing: self.card_spacing.or(fallback.card_spacing),
            card_title_size: self.card_title_size.or(fallback.card_title_size),
            card_gap: self.card_gap.or(fallback.card_gap),
            join: self.join.or(fallback.join),
            size: self.size.or(fallback.size),
            text_size: self.text_size.or(fallback.text_size),
            weight: self.weight.or(fallback.weight),
            // Our own `text-*` size replaces an inherited leading.
            line_height: self.line_height().or(fallback.line_height()),
            font: self.font.or(fallback.font),
            disabled: self.disabled || fallback.disabled,
            selectable: self.selectable.or(fallback.selectable),
            conversation_alignment: self
                .conversation_alignment
                .or(fallback.conversation_alignment),
        }
    }
}

/// A builder that receives cascading props from its parent and turns into an
/// iced [`Element`].
///
/// The trait takes no lifetime so that `Box<dyn Compose + 'a>` (and therefore
/// [`View<'a>`]) is covariant in `'a`, like [`Element`]: the produced
/// element's lifetime is chosen by the caller and bounded by the builder and message.
pub trait Compose<Message, T = Theme, R = Renderer> {
    /// Whether this composition contains a footer belonging to the current Card.
    /// Nested Card roots stop the search at their own boundary.
    fn has_card_footer(&self) -> bool {
        false
    }

    /// Whether this child starts a nested group with independent joining geometry.
    fn is_button_group(&self) -> bool {
        false
    }

    /// Receive the props an ancestor cascades. Implementors keep their own
    /// explicit settings and fill only what is unset; containers forward
    /// `from` to their children.
    fn inherit(&mut self, _from: &Inherited) {}

    /// Turn into an iced [`Element`]. A parent may store the resulting child
    /// element, so its messages must live as long as the element.
    fn compose<'a>(self: Box<Self>) -> Element<'a, Message, T, R>
    where
        Self: 'a,
        Message: 'a;
}

/// A type-erased [`Compose`] for storing different kinds of children together.
///
/// Covariant in `'a` (just like [`Element`]) so children of different
/// lifetimes can sit side by side in [`column!`](crate::column!) and
/// [`row!`](crate::row!).
pub struct View<'a, Message = (), T = Theme, R = Renderer>(Box<dyn Compose<Message, T, R> + 'a>);

impl<'a, Message: 'a, T: 'a, R: 'a> View<'a, Message, T, R> {
    /// Query Card footer presence before erasing the composition into widgets.
    pub fn has_card_footer(&self) -> bool {
        self.0.has_card_footer()
    }

    /// Wrap any [`Compose`] implementor.
    pub fn new(child: impl Compose<Message, T, R> + 'a) -> Self {
        #[cfg(feature = "symbols")]
        crate::font::load();
        Self(Box::new(child))
    }

    pub(crate) fn is_button_group(&self) -> bool {
        self.0.is_button_group()
    }

    /// Push cascading props into the child.
    pub fn inherit(&mut self, from: &Inherited) {
        self.0.inherit(from);
    }

    /// Turn the child into an iced [`Element`].
    pub fn compose(self) -> Element<'a, Message, T, R> {
        self.0.compose()
    }

    /// Map the message type, like [`Element::map`](iced_widget::Widget::map).
    ///
    /// The mapping is deferred to [`compose`](Self::compose), so props pushed
    /// into the mapped slot still reach the child.
    pub fn map<B>(self, f: impl Fn(Message) -> B + 'a) -> View<'a, B, T, R>
    where
        Message: 'a,
        B: 'static,
        T: 'static,
        R: iced_core::Renderer + 'static,
    {
        View::new(Mapped {
            slot: self,
            mapper: Box::new(f),
        })
    }
}

// A typed parent can hold either a concrete Compose child or an erased View.
impl<Message, T, R> Compose<Message, T, R> for View<'_, Message, T, R> {
    fn has_card_footer(&self) -> bool {
        self.0.has_card_footer()
    }

    fn is_button_group(&self) -> bool {
        self.0.is_button_group()
    }

    fn inherit(&mut self, from: &Inherited) {
        self.0.inherit(from);
    }

    fn compose<'a>(self: Box<Self>) -> Element<'a, Message, T, R>
    where
        Self: 'a,
    {
        self.0.compose()
    }
}

/// A [`View`] whose messages are mapped once it composes.
struct Mapped<'a, A, B, T, R> {
    slot: View<'a, A, T, R>,
    mapper: Box<dyn Fn(A) -> B + 'a>,
}

impl<'a, A, B, T, R> Compose<B, T, R> for Mapped<'a, A, B, T, R>
where
    A: 'a,
    B: 'static,
    T: 'static,
    R: iced_core::Renderer + 'static,
{
    fn has_card_footer(&self) -> bool {
        self.slot.has_card_footer()
    }

    fn is_button_group(&self) -> bool {
        self.slot.is_button_group()
    }
    fn inherit(&mut self, from: &Inherited) {
        self.slot.inherit(from);
    }

    fn compose<'b>(self: Box<Self>) -> Element<'b, B, T, R>
    where
        Self: 'b,
    {
        let Mapped { slot, mapper } = *self;
        slot.compose().map(mapper).boxed()
    }
}

impl<'a, Message: 'a, T: 'a, R: 'a> From<View<'a, Message, T, R>> for Element<'a, Message, T, R> {
    fn from(slot: View<'a, Message, T, R>) -> Self {
        slot.compose()
    }
}

impl<'a, Message: 'a> From<&'a str> for View<'a, Message> {
    fn from(s: &'a str) -> Self {
        View::new(Text::new(s))
    }
}

impl<'a, Message: 'a> From<String> for View<'a, Message> {
    fn from(s: String) -> Self {
        View::new(Text::new(s))
    }
}

impl<'a, Message: 'a> From<std::borrow::Cow<'a, str>> for View<'a, Message> {
    fn from(s: std::borrow::Cow<'a, str>) -> Self {
        View::new(Text::new(s))
    }
}

impl<'a, Message: 'a, T: 'a, R: 'a> From<Element<'a, Message, T, R>> for View<'a, Message, T, R> {
    fn from(element: Element<'a, Message, T, R>) -> Self {
        View::new(element)
    }
}

impl<'a, Message, T, R> Compose<Message, T, R> for Element<'a, Message, T, R> {
    fn compose<'b>(self: Box<Self>) -> Element<'b, Message, T, R>
    where
        Self: 'b,
    {
        // `Self: 'b` gives `'a: 'b`; Element is covariant in its lifetime.
        *self
    }
}

// Builders that already implement Compose for their concrete children
// can enter either public type without an intermediate conversion.
macro_rules! from_compose {
    ([$($param:ident),*] $ty:ty) => {
        impl<'a, Message: 'a, $($param),*> From<$ty> for $crate::View<'a, Message>
        where $ty: $crate::compose::Compose<Message> + 'a,
        {
            fn from(widget: $ty) -> Self {
                Self::new(widget)
            }
        }

        impl<'a, Message: 'a, $($param),*> From<$ty>
            for iced_core::Element<'a, Message, icedcn_core::Theme, iced_widget::Renderer>
        where $ty: $crate::compose::Compose<Message> + 'a,
        {
            fn from(widget: $ty) -> Self {
                use $crate::compose::Compose as _;
                Box::new(widget).compose()
            }
        }
    };
}

pub(crate) use from_compose;

// Normalize child slots only when a parent needs a View. Mixed macros
// already supply Views, so their conversions are the identity.
macro_rules! from_slots {
    ([$($slot:ident),+ $(; $($extra:tt)+)?] $ty:ty, |$widget:ident| $body:expr) => {
        $crate::compose::from_slots!([$($slot: Into<$crate::View<'a, Message>>),+ $(; $($extra)+)?] $ty, |$widget| $body);
    };
    ([$($slot:ident: $bound:path),+ $(; $($extra:tt)+)?] $ty:ty, |$widget:ident| $body:expr) => {
        impl<'a, Message: 'a $(+ $($extra)+)?, $($slot: $bound),+> From<$ty>
            for $crate::View<'a, Message>
        {
            fn from($widget: $ty) -> Self {
                Self::new($body)
            }
        }

        impl<'a, Message: 'a $(+ $($extra)+)?, $($slot: $bound),+> From<$ty>
            for iced_core::Element<'a, Message, icedcn_core::Theme, iced_widget::Renderer>
        {
            fn from(widget: $ty) -> Self {
                $crate::View::from(widget).compose()
            }
        }
    };
}

pub(crate) use from_slots;

macro_rules! from_child {
    ($name:ident { $($field:ident),* $(,)? }) => {
        $crate::compose::from_slots!([W] $name<W>, |widget| $name {
            content: widget.content.into(),
            $($field: widget.$field,)*
        });
    };
}

pub(crate) use from_child;

macro_rules! from_list {
    ($name:ident { $items:ident $(, $field:ident)* $(,)? }) => {
        $crate::compose::from_slots!([W] $name<W>, |widget| $name {
            $items: widget.$items.into_iter().map(Into::into).collect(),
            $($field: widget.$field,)*
        });
    };
}

pub(crate) use from_list;

/// Implement [`Compose`] and `From<_> for View` for a stock iced widget: no
/// props to receive, boxed on compose. A widget with more type parameters
/// lists all of them, `Message` included, in brackets before its type.
macro_rules! compose_widget {
    ([$($generics:tt)*] $ty:ty) => {
        impl<'a, $($generics)*> Compose<Message> for $ty {
            fn compose<'b>(self: Box<Self>) -> Element<'b, Message, Theme, Renderer>
            where
                Self: 'b,
            {
                (*self).boxed()
            }
        }

        impl<'a, $($generics)*> From<$ty> for View<'a, Message> {
            fn from(widget: $ty) -> Self {
                View::new(widget)
            }
        }
    };
    ($ty:ty) => {
        compose_widget!([Message: 'a] $ty);
    };
    ($ty:ty where $($bounds:tt)*) => {
        compose_widget!([Message: 'a $($bounds)*] $ty);
    };
}

type El<'a, Message> = Element<'a, Message, Theme, Renderer>;

compose_widget!(iced_widget::Button<'a, Message, El<'a, Message>, Theme> where + Clone);
compose_widget!(iced_widget::Checkbox<'a, Message, Theme, Renderer> where + Clone);
compose_widget!(iced_widget::Column<El<'a, Message>> where + Clone);
compose_widget!(iced_widget::Container<'a, El<'a, Message>, Theme> where + Clone);
compose_widget!(iced_widget::Float<'a, El<'a, Message>, Theme> where + Clone);
compose_widget!(iced_widget::Grid<El<'a, Message>> where + Clone);
compose_widget!(iced_widget::Image);
compose_widget!(iced_widget::MouseArea<'a, Message, El<'a, Message>> where + Clone);
compose_widget!(iced_widget::Pin<El<'a, Message>> where + Clone);
compose_widget!(iced_widget::ProgressBar<'a, Theme>);
compose_widget!(iced_widget::QRCode<'a, Theme>);
compose_widget!(iced_widget::Radio<'a, Message, Theme> where + Clone);
compose_widget!(iced_widget::Row<El<'a, Message>> where + Clone);
compose_widget!(iced_widget::Rule<'a, Theme>);
compose_widget!(iced_widget::Scrollable<'a, Message, El<'a, Message>, Theme> where + Clone);
compose_widget!(
    [Message: 'a, K: iced_widget::sensor::Key + 'a]
    iced_widget::Sensor<'a, K, Message, El<'a, Message>>
);
compose_widget!(iced_widget::Space);
compose_widget!(iced_widget::Stack<El<'a, Message>> where + Clone);
compose_widget!(crate::sticky::Sticky<El<'a, Message>> where + Clone);
#[cfg(feature = "svg")]
compose_widget!(iced_widget::Svg<'a, Theme>);
compose_widget!(iced_widget::Text<'a, Theme>);
compose_widget!(iced_widget::TextInput<'a, Message, Theme> where + Clone);
compose_widget!(iced_widget::Toggler<'a, Message, Theme> where + Clone);
compose_widget!(iced_widget::Tooltip<El<'a, Message>, El<'a, Message>> where + Clone);
// With any link type, text without links would need a type annotation.
compose_widget!(iced_widget::text::Rich<'a, Message, Message, Theme> where + Clone);

compose_widget!(iced_widget::Hover<El<'a, Message>, El<'a, Message>>);
compose_widget!(iced_widget::Opaque<El<'a, Message>>);
compose_widget!(iced_widget::Responsive<'a, El<'a, Message>>);
compose_widget!(iced_widget::Sticky<El<'a, Message>>);
compose_widget!(iced_widget::Void);
compose_widget!(iced_widget::image::Viewer<iced_widget::image::Handle>);
compose_widget!(iced_widget::row::Wrapping<El<'a, Message>>);
compose_widget!(iced_widget::table::Table<'a, Message, Theme, Renderer>);
compose_widget!(iced_widget::Anchored<'a, El<'a, Message>, El<'a, Message>, Message, Theme>);
// `iced_widget::popover` wraps its popup in iced's Opaque.
compose_widget!(
    [Message: Clone + 'a, V: iced_core::Widget<Message, Theme, Renderer> + 'a]
    iced_widget::Popover<El<'a, Message>, V, Message>
);
compose_widget!(
    [Message: 'a, T: iced_core::theme::Base + 'a]
    iced_widget::Themer<'a, Message, T, Renderer>
);
// Lazy keeps its content between views.
compose_widget!(
    [Message: 'static, D: std::hash::Hash + 'a]
    iced_widget::Lazy<'a, El<'static, Message>, D>
);
compose_widget!(
    [Message: 'a, P: iced_widget::transition::Program]
    iced_widget::transition::Transition<'a, Message, El<'a, Message>, P>
);
compose_widget!(
    [Message: 'a, K: Clone + PartialEq + 'static]
    iced_widget::keyed::Column<K, El<'a, Message>>
);
// A pane without a title bar has Void as its title.
compose_widget!(
    [Message: 'a, T: iced_core::Widget<Message, Theme, Renderer> + 'a]
    iced_widget::PaneGrid<'a, Message, T, El<'a, Message>, Theme, Renderer>
);
compose_widget!(
    [Message: 'a, P: iced_widget::canvas::Program<Message, Theme, Renderer> + 'a]
    iced_widget::Canvas<P, Message, Theme, Renderer>
);
#[cfg(feature = "wgpu")]
compose_widget!(
    [Message: 'a, P: iced_widget::shader::Program<Message> + 'a]
    iced_widget::Shader<Message, P>
);
compose_widget!(
    [Message: Clone + 'a, T: Copy + num_traits::AsPrimitive<f64> + num_traits::FromPrimitive + 'a]
    iced_widget::VerticalSlider<'a, T, Message, Theme>
);
compose_widget!(
    [Message: 'a, Parser: iced_core::text::Parser + 'a]
    iced_widget::TextEditor<'a, Parser, Message, Theme, Renderer>
);
// `Element::map` keeps the mapped widget's type.
compose_widget!(
    [
        Message: 'static,
        A: 'a,
        W: iced_core::Widget<A, Theme, Renderer> + 'a,
        F: Fn(A) -> Message + 'a
    ]
    iced_core::widget::Map<W, F, A>
);

impl<'a, T, Message> Compose<Message> for iced_widget::Slider<'a, T, Message, Theme>
where
    T: Copy + num_traits::AsPrimitive<f64> + num_traits::FromPrimitive + 'a,
    Message: Clone + 'a,
{
    fn compose<'b>(self: Box<Self>) -> El<'b, Message>
    where
        Self: 'b,
    {
        (*self).boxed()
    }
}

impl<'a, T, Message, Values> Compose<Message>
    for crate::slider::Slider<'a, T, Message, Theme, Values>
where
    Values: crate::slider::Thumbs<T> + 'a,
    T: Copy + PartialOrd + num_traits::AsPrimitive<f64> + num_traits::FromPrimitive + 'a,
    Message: Clone + 'a,
{
    fn inherit(&mut self, from: &Inherited) {
        self.is_disabled |= from.is_disabled();
    }

    fn compose<'b>(self: Box<Self>) -> El<'b, Message>
    where
        Self: 'b,
    {
        (*self).boxed()
    }
}

impl<'a, T, L, V, Message> Compose<Message> for iced_widget::PickList<'a, T, L, V, Message, Theme>
where
    T: PartialEq + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    Message: Clone + 'a,
{
    fn compose<'b>(self: Box<Self>) -> El<'b, Message>
    where
        Self: 'b,
    {
        (*self).boxed()
    }
}

impl<'a, T, Message> Compose<Message> for iced_widget::ComboBox<'a, T, Message, Theme>
where
    T: std::fmt::Display + Clone + 'static,
    Message: Clone + 'a,
{
    fn compose<'b>(self: Box<Self>) -> El<'b, Message>
    where
        Self: 'b,
    {
        (*self).boxed()
    }
}

impl<'a, T, Message> From<iced_widget::Slider<'a, T, Message, Theme>> for View<'a, Message>
where
    T: Copy + num_traits::AsPrimitive<f64> + num_traits::FromPrimitive + 'a,
    Message: Clone + 'a,
{
    fn from(widget: iced_widget::Slider<'a, T, Message, Theme>) -> Self {
        View::new(widget)
    }
}

impl<'a, T, Message, Values> From<crate::slider::Slider<'a, T, Message, Theme, Values>>
    for View<'a, Message>
where
    Values: crate::slider::Thumbs<T> + 'a,
    T: Copy + PartialOrd + num_traits::AsPrimitive<f64> + num_traits::FromPrimitive + 'a,
    Message: Clone + 'a,
{
    fn from(widget: crate::slider::Slider<'a, T, Message, Theme, Values>) -> Self {
        View::new(widget)
    }
}

impl<'a, T, L, V, Message> From<iced_widget::PickList<'a, T, L, V, Message, Theme>>
    for View<'a, Message>
where
    T: PartialEq + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    Message: Clone + 'a,
{
    fn from(widget: iced_widget::PickList<'a, T, L, V, Message, Theme>) -> Self {
        View::new(widget)
    }
}

impl<'a, T, Message> From<iced_widget::ComboBox<'a, T, Message, Theme>> for View<'a, Message>
where
    T: std::fmt::Display + Clone + 'static,
    Message: Clone + 'a,
{
    fn from(widget: iced_widget::ComboBox<'a, T, Message, Theme>) -> Self {
        View::new(widget)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::Cell;
    use std::rc::Rc;

    /// Records what it inherits first.
    #[derive(Clone, Default)]
    struct Probe(Rc<Cell<Option<Inherited>>>);

    impl Probe {
        fn size(&self) -> Option<Size> {
            self.0.get().and_then(|inherited| inherited.size())
        }
    }

    impl<M: 'static> Compose<M> for Probe {
        fn inherit(&mut self, from: &Inherited) {
            if self.0.get().is_none() {
                self.0.set(Some(*from));
            }
        }

        fn compose<'a>(self: Box<Self>) -> El<'a, M>
        where
            Self: 'a,
        {
            iced_widget::Space::new().boxed()
        }
    }

    #[test]
    fn explicit_props_win_and_disabled_is_a_union() {
        let own = Inherited::default().with_size(Size::Sm);
        let parent = Inherited::default()
            .with_size(Size::Lg)
            .with_weight(Weight::Bold)
            .with_disabled(true);

        let merged = own.or(parent);

        assert_eq!(merged.size(), Some(Size::Sm));
        assert_eq!(merged.weight(), Some(Weight::Bold));
        assert!(merged.is_disabled());
        assert!(
            Inherited::default()
                .with_disabled(true)
                .or(Inherited::default())
                .is_disabled()
        );
    }

    #[test]
    fn text_size_keeps_control_density_and_cascades_its_own_leading() {
        let label = Size::Text {
            size: 12.,
            leading: 1.5,
        };
        let inherited = Inherited::default()
            .with_size(Size::Lg)
            .with_text_size(label);
        assert_eq!(inherited.size(), Some(Size::Lg));
        assert_eq!(inherited.text_size(), Some(label));
        assert_eq!(inherited.line_height(), Some(LineHeight::Relative(1.5)));
    }

    #[test]
    fn typed_children_work_with_different_message_types() {
        use crate::{Container, Kbd, Motion, center, empty, item, kbd, motion};
        use iced_widget::{Image, image};

        fn shortcut(label: &str) -> Container<Motion<Kbd<&str>>> {
            center(motion(kbd(label)))
        }

        let label = String::from("Ctrl");
        let _: View<'_, u8> = shortcut(&label).into();
        let _: El<'_, String> = shortcut(&label).into();

        let cover: item::Media<Image> = item::media(image("cover.png")).style(item::Image);
        let icon: empty::Media<Image> = empty::media(image("icon.png")).style(empty::Icon);
        let _: View<'_, bool> = cover.into();
        let _: El<'_, bool> = icon.into();
    }

    #[test]
    fn keycaps_set_the_size_of_a_typed_child() {
        use crate::{container, kbd, motion};

        let seen = Probe::default();
        let mut view: View<'_, bool> = View::new(container(motion(kbd(seen.clone()))));
        view.inherit(&Inherited::default().with_size(Size::Lg));
        let _ = view.compose();
        assert_eq!(seen.size(), Some(Size::Xs));
    }

    #[test]
    fn nested_wrappers_forward_disabled_state_and_mapped_messages() {
        use crate::{button, container, empty, item, motion};
        use iced_core::Point;
        use iced_test::Simulator;
        use iced_test::simulator::click;
        use iced_widget::Space;

        let message = String::from("press");
        for disabled in [false, true] {
            let child: View<'_, &str> = button(Space::new().width(40).height(40))
                .on_press(message.as_str())
                .into();
            let media = item::media(empty::media(child.map(str::to_owned)));
            let mut view: View<'_, String> = container(motion(media).animate(false)).into();
            view.inherit(&Inherited::default().with_disabled(disabled));

            let mut ui = Simulator::new(view.compose());
            ui.point_at(Point::new(10.0, 10.0));
            ui.simulate(click());
            assert!(ui.drain().eq((!disabled).then_some(&message).cloned()));
        }
    }

    #[test]
    fn mapped_slots_still_receive_the_cascade() {
        let seen = Probe::default();
        let slot: View<'_, u8> = View::new(seen.clone());
        let mut mapped: View<'_, u16> = slot.map(u16::from);

        mapped.inherit(&Inherited::default().with_size(Size::Xs));
        let _ = mapped.compose();

        assert_eq!(seen.size(), Some(Size::Xs));
    }

    #[test]
    fn layers_and_mouse_areas_forward_size_and_disabled_state() {
        use crate::{container, hover, mouse_area, opaque, stack};

        let probes: [Probe; 7] = Default::default();
        let [covered, area, base, top, under, first, second] = probes.clone();
        let views: [View<'_, u8>; 4] = [
            View::new(container(opaque(covered))),
            View::new(mouse_area(area).on_press(1)),
            View::new(hover(base, top)),
            View::new(stack([first, second]).push_under(under)),
        ];
        for mut view in views {
            view.inherit(&Inherited::default().with_size(Size::Lg).with_disabled(true));
            let _ = view.compose();
        }

        for probe in probes {
            assert_eq!(probe.size(), Some(Size::Lg));
            assert!(probe.0.get().is_some_and(|seen| seen.is_disabled()));
        }
    }

    #[test]
    fn layers_and_mouse_areas_take_any_child_and_enter_either_type() {
        use crate::{container, hover, mouse_area, opaque, stack};
        use iced_widget::Space;

        let _: View<'_, u8> = container(opaque(container("text"))).into();
        let _: El<'_, u8> = container(opaque(container("text"))).into();
        let _: View<'_, u8> = container(mouse_area(hover("base", container("top")))).into();
        let _: El<'_, u8> = container(mouse_area(hover("base", container("top")))).into();
        let _: View<'_, u8> = stack![opaque("text"), Space::new(), stack![]].into();
        let _: El<'_, u8> = stack([container("text")]).into();
    }

    #[test]
    fn an_opaque_layer_blocks_presses_and_the_wheel_only_when_asked() {
        use crate::{mouse_area, opaque, scrollable, stack};
        use iced_core::{Event, Point, mouse};
        use iced_test::Simulator;
        use iced_test::simulator::click;
        use iced_widget::Space;

        #[derive(Debug, Clone, PartialEq)]
        enum Message {
            Press,
            Scroll,
        }

        let page = || {
            let tall = Space::new().width(100).height(1000);
            scrollable(mouse_area(tall).on_press(Message::Press))
                .on_scroll(|_| Message::Scroll)
                .width(100)
                .height(100)
        };
        let cover = |capture| opaque(Space::new().width(100).height(100)).capture_scroll(capture);
        let layers: [(View<'_, Message>, &[Message]); 3] = [
            (stack![page()].into(), &[Message::Press, Message::Scroll]),
            (stack![page(), cover(false)].into(), &[Message::Scroll]),
            (stack![page(), cover(true)].into(), &[]),
        ];
        for (view, expected) in layers {
            let mut ui = Simulator::new(view.compose());
            ui.point_at(Point::new(50.0, 50.0));
            ui.simulate(click());
            ui.simulate([Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -50.0 },
            })]);
            let messages: Vec<Message> = ui.drain().collect();
            assert_eq!(messages, expected);
        }
    }

    #[test]
    fn stacks_lay_out_void_children_as_iced_does() {
        use crate::stack;
        use iced_core::layout::Limits;
        use iced_core::renderer::Headless;
        use iced_core::widget::Tree;
        use iced_core::{Size, Widget as _};
        use iced_test::futures::futures::executor::block_on;
        use iced_widget::{Space, void};

        type Child = El<'static, ()>;

        let renderer =
            block_on(Renderer::new(Default::default(), None)).expect("headless renderer");
        let sizes = |mut element: Child| -> Vec<Size> {
            let mut tree = Tree::new(&element);
            tree.diff(&mut element);
            let limits = Limits::new(Size::ZERO, Size::new(100.0, 100.0));
            element.layout(&mut tree, &renderer, &limits);
            std::iter::once(tree.size)
                .chain(tree.children.iter().map(|child| child.size))
                .collect()
        };

        let space = |side: u32| -> Child { Space::new().width(side).height(side).boxed() };
        let children = || [void().boxed(), space(20), void().boxed(), space(10)];
        let ours = stack(children())
            .push_under(space(5))
            .push_under(void().boxed())
            .push(void().boxed());
        let iced = iced_widget::Stack::with_children(children())
            .push_under(space(5))
            .push_under(void().boxed())
            .push(void().boxed());

        assert_eq!(sizes(ours.into()), sizes(iced.boxed()));
    }

    /// Every stock widget here enters a View without `.boxed()`.
    #[test]
    fn stock_widgets_join_a_view() {
        use iced_core::Animation;
        use iced_widget::{Space, canvas, keyed, pane_grid, table, text_editor};

        type Content = El<'static, u8>;

        struct Drawing;

        impl canvas::Program<u8, Theme, Renderer> for Drawing {
            type State = ();

            fn draw(
                &self,
                _state: &(),
                _renderer: &Renderer,
                _theme: &Theme,
                _bounds: iced_core::Rectangle,
                _cursor: iced_core::mouse::Cursor,
            ) -> Vec<canvas::Geometry<Renderer>> {
                Vec::new()
            }
        }

        #[cfg(feature = "wgpu")]
        fn _shader<'a>(program: impl iced_widget::shader::Program<u8> + 'a) -> View<'a, u8> {
            iced_widget::shader(program).into()
        }

        let content = || -> Content { Space::new().boxed() };
        let key = String::from("key");
        let editor = text_editor::Content::new();
        let (panes, _) = pane_grid::State::new(());

        let _: Vec<View<'_, u8>> = vec![
            iced_widget::anchored(content(), content()).into(),
            iced_widget::canvas(Drawing).into(),
            iced_widget::hover(content(), content()).into(),
            iced_widget::image::Viewer::new("cover.png").into(),
            iced_widget::lazy(1, |_| content()).into(),
            iced_widget::opaque(content()).into(),
            iced_widget::pane_grid(&panes, |_, _, _| pane_grid::Content::new(content())).into(),
            iced_widget::popover(content(), Some(content())).into(),
            iced_widget::responsive(|_| content()).into(),
            iced_widget::row([content()]).wrap().into(),
            iced_widget::sensor(content()).key(1).into(),
            iced_widget::sensor(content()).key_ref(&key).into(),
            iced_widget::Sticky::new(content()).into(),
            iced_widget::table([table::column(content(), |_: u8| content())], [1]).into(),
            iced_widget::text_editor(&editor).into(),
            iced_widget::themer(Some(iced_core::Theme::Dark), iced_widget::space()).into(),
            iced_widget::transition(1.0, || Animation::new(0.0), |_, _| content()).into(),
            iced_widget::vertical_slider(0..=10, 5, |value| value).into(),
            iced_widget::void().into(),
            keyed::Column::with_children([(1, content())]).into(),
            content().map(u8::reverse_bits).into(),
        ];
    }
}
