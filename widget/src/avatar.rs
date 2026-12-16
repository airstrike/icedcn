//! Avatar — circular image with text fallback.
//!
//! Three sizes (`Sm` 24px, `Default` 32px, `Lg` 40px), an optional corner
//! [`badge`], and a [`group`] constructor for negative-space overlap with an
//! optional trailing count chip via [`group::Group::count`].
//!
//! # Example
//!
//! ```ignore
//! use icedcn::widget::avatar;
//!
//! // Stand-alone, with an image and an initials fallback.
//! avatar(my_image_handle).fallback("CN")
//!
//! // No image — the fallback initials always render.
//! avatar(None).fallback("CN")
//!
//! // Sized — `.size(avatar::Lg)` for 40px, `.size(avatar::Sm)` for 24px.
//! avatar(None).fallback("ER").size(avatar::Lg)
//!
//! // Corner badge (presence dot).
//! avatar::badge(avatar(None).fallback("CN"), avatar::dot())
//!
//! // Group with three avatars and a `+3` count.
//! avatar::group([
//!     avatar(None).fallback("CN"),
//!     avatar(None).fallback("LR"),
//!     avatar(None).fallback("ER"),
//! ])
//! .count("+3")
//! ```
//!
//! The fallback is visible while the renderer decodes the image and if it fails.

pub mod badge;
pub mod group;
mod widget;

use crate::text;
use iced_core::Length::Fill;
use iced_core::image::Handle;
use iced_widget::{Renderer, Space, Widget};
use icedcn_core::Theme;
use icedcn_core::theme::avatar::badge_style;
use icedcn_core::theme::container::{Style, StyleFn};

use crate::compose::{Compose, Inherited, View};
use crate::container::widget::Container;

pub use crate::__avatar_group as group;
#[doc(inline)]
pub use badge::{badge, dot};
#[doc(inline)]
pub use group::group;

// Re-export the size variant unit structs so callers reach them via
// `avatar::Sm`, `avatar::Default`, `avatar::Lg` — the same name shape the
// theme catalog uses, kept consistent across the call site.
#[doc(inline)]
pub use icedcn_core::theme::avatar::{Default, Geometry, Lg, Sm};

/// Size variant for an [`Avatar`].
///
/// Stored as the same `Geometry` tuple the theme exposes so we don't
/// duplicate diameter / font-size / badge-size constants on the widget
/// side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size(Geometry);

impl Size {
    /// Resolved geometry for this size — diameter, font size, and badge
    /// chip dimensions in logical pixels.
    pub fn geometry(self) -> Geometry {
        self.0
    }
}

impl From<f32> for Size {
    fn from(diameter: f32) -> Self {
        Self(Geometry {
            diameter: diameter.max(0.0),
            ..Geometry::DEFAULT
        })
    }
}

impl From<Default> for Size {
    fn from(_: Default) -> Self {
        Self(Geometry::DEFAULT)
    }
}

impl From<Sm> for Size {
    fn from(_: Sm) -> Self {
        Self(Geometry::SM)
    }
}

impl From<Lg> for Size {
    fn from(_: Lg) -> Self {
        Self(Geometry::LG)
    }
}

impl std::default::Default for Size {
    fn default() -> Self {
        Self(Geometry::DEFAULT)
    }
}

/// Builder for an avatar widget.
///
/// An image handle renders the image
/// (clipped to a circle); `None` renders [`fallback`](Self::fallback) text
/// centered on the muted surface.
pub struct Avatar<'a, F = &'a str, B = Space> {
    image: Option<Handle>,
    fallback: F,
    size: Size,
    /// 2px outer ring colored to the page background. Set by
    /// [`group`](crate::avatar::group) on every avatar it composes so
    /// overlapping avatars look visually separated. Stand-alone avatars
    /// leave this `false`.
    ring: bool,
    badge: Option<B>,
    style: Option<StyleFn<'a, Theme>>,
    badge_style: StyleFn<'a, Theme>,
    inherited: Inherited,
}

/// Create an [`Avatar`] from an image handle or an optional image handle.
///
/// Pass `None` to always render the fallback content; pass a handle
/// to render the image (clipped to a circle).
pub fn avatar<'a>(image: impl Into<Option<Handle>>) -> Avatar<'a> {
    Avatar {
        image: image.into(),
        fallback: "",
        size: Size::default(),
        ring: false,
        badge: None,
        style: None,
        badge_style: Box::new(|theme| {
            let mut style = badge_style(theme);
            style.border.width = 0.0;
            style
        }),
        inherited: Inherited::default(),
    }
}

impl From<Handle> for Avatar<'_> {
    fn from(image: Handle) -> Self {
        avatar(image)
    }
}

impl<'a, F, B> Avatar<'a, F, B> {
    /// Set the content shown while an image loads, if decoding fails, or without an image.
    ///
    /// Typically the user's initials (`"CN"`, `"ER"`) but accepts any
    /// `View` — an icon, a single character, etc.
    pub fn fallback<W>(self, content: W) -> Avatar<'a, W, B> {
        self.map(|_| content, |badge| badge)
    }

    fn map<T, U>(
        self,
        fallback: impl FnOnce(F) -> T,
        badge: impl FnOnce(Option<B>) -> Option<U>,
    ) -> Avatar<'a, T, U> {
        Avatar {
            image: self.image,
            fallback: fallback(self.fallback),
            badge: badge(self.badge),
            size: self.size,
            ring: self.ring,
            style: self.style,
            badge_style: self.badge_style,
            inherited: self.inherited,
        }
    }

    /// Set the avatar's size variant. Defaults to [`Default`] (32px).
    pub fn size(mut self, size: impl Into<Size>) -> Self {
        self.size = size.into();
        self
    }

    /// Customize the circular surface, fallback color and inset border.
    pub fn style(mut self, style: impl Fn(&Theme) -> Style + 'a) -> Self {
        self.style = Some(Box::new(style));
        self
    }

    /// Customize the badge surface and text color, keeping its outer ring.
    pub fn badge_style(mut self, style: impl Fn(&Theme) -> Style + 'a) -> Self {
        self.badge_style = Box::new(style);
        self
    }

    /// Resolved geometry for this avatar — exposed so [`badge`] and
    /// [`group`] can compose the corner badge / count chip at the right
    /// dimensions without re-parsing the size.
    pub fn geometry(&self) -> Geometry {
        self.size.geometry()
    }

    /// Enable the two-pixel outer ring that separates overlapping avatars in a group.
    pub(crate) fn ring(mut self, ring: bool) -> Self {
        self.ring = ring;
        self
    }
}

impl<'a, Message: 'a, F, B> From<Avatar<'a, F, B>>
    for iced_core::Element<'a, Message, Theme, Renderer>
where
    F: Into<View<'a, Message>>,
    B: Into<View<'a, Message>>,
{
    fn from(avatar: Avatar<'a, F, B>) -> Self {
        View::from(avatar).compose()
    }
}

impl<'a, Message: 'a, F, B> From<Avatar<'a, F, B>> for View<'a, Message>
where
    F: Into<View<'a, Message>>,
    B: Into<View<'a, Message>>,
{
    fn from(avatar: Avatar<'a, F, B>) -> Self {
        View::new(group::member(avatar))
    }
}

impl<Message, F: Compose<Message>, B: Compose<Message>> Compose<Message> for Avatar<'_, F, B> {
    fn inherit(&mut self, from: &Inherited) {
        self.inherited = self.inherited.or(*from);
    }

    fn compose<'b>(self: Box<Self>) -> iced_core::Element<'b, Message, Theme, Renderer>
    where
        Self: 'b,
        Message: 'b,
    {
        let Avatar {
            image,
            mut fallback,
            size,
            ring,
            badge,
            style,
            badge_style,
            inherited,
        } = *self;
        let geometry = size.geometry();
        fallback.inherit(
            &Inherited::default()
                // `text-sm`, `text-xs` on the small avatar.
                .with_size(if geometry.font_size == 12.0 {
                    text::size::XS
                } else {
                    text::size::SM
                })
                .with_selectable(false)
                .or(inherited),
        );
        let mut children = vec![Container::new(Box::new(fallback).compose()).center(Fill)];
        if let Some(mut badge) = badge {
            let icon = if geometry.badge_icon_size == 0.0 {
                // Keep the dot, but do not compose an invisible glyph.
                Space::new().boxed()
            } else {
                badge.inherit(
                    &Inherited::default()
                        .with_size(crate::Size::Custom(geometry.badge_icon_size))
                        .with_line_height(iced_core::Pixels(geometry.badge_icon_size))
                        .with_selectable(false)
                        .or(inherited),
                );
                Box::new(badge).compose()
            };
            children.push(Container::new(icon).center(Fill));
        }
        widget::Avatar {
            handle: image,
            children,
            geometry,
            ring,
            style,
            badge_style,
        }
        .boxed()
    }
}
