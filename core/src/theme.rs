//! Theme type with Catalog implementations for iced widgets.
//!
//! Theme wraps a `Design` and exposes per-role palettes via `Deref` —
//! `theme.muted.base` reads through to `Design::muted.base`. The
//! `tinted(Tint)` accessor returns the palette for a given role by
//! value (Palette is 64 bytes Copy).

pub mod accordion;
pub mod alert;
pub mod alert_dialog;
pub mod avatar;
pub mod badge;
pub mod button;
pub mod calendar;
#[cfg(feature = "chart")]
pub mod chart;
pub mod checkbox;
pub mod code_block;
pub mod combo_box;
pub mod container;
pub mod dialog;
pub mod empty;
pub mod field;
pub mod float;
pub mod input_group;
pub mod item;
pub mod kbd;
#[cfg(feature = "markdown")]
pub mod markdown;
pub mod media;
pub mod menu;
pub mod native_select;
pub mod pick_list;
pub mod popover;
pub mod progress_bar;
pub mod qr_code;
pub mod radio;
pub mod rule;
pub mod scrollable;
pub mod select;
pub mod sidebar;
pub mod slider;
#[cfg(feature = "svg")]
pub mod svg;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod text;
pub mod text_input;
pub mod textarea;
pub mod toast;
pub mod toggle;
pub mod tooltip;
pub mod tweak;
pub mod variant;

pub use tweak::{
    Bg, Fg, Token, Tweak, active, align, alpha, bg, border, disabled, family, fg, focus, hover,
    italic, line_height, opaque, radius, ring, size, weight,
};
pub use variant::{Destructive, Ghost, Invalid, Link, Muted, Outline, Secondary, Tweaked};

use std::ops::Deref;

use iced_core::text::mark;

use crate::Design;
use crate::palette::Palette;
use crate::style::Tint;

/// Theme for icedcn components.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    design: Design,
}

impl Theme {
    pub fn new(design: Design) -> Self {
        Self { design }
    }

    pub fn light() -> Self {
        Self::new(Design::light())
    }

    pub fn dark() -> Self {
        Self::new(Design::dark())
    }

    pub fn design(&self) -> &Design {
        &self.design
    }

    /// This theme with every color at `opacity` of its alpha, for drawing
    /// content that fades in or out. The surfaces and text drawn from it
    /// fade together, since iced has no group opacity.
    #[must_use]
    pub fn faded(&self, opacity: f32) -> Self {
        let mut design = self.design.clone();
        for palette in [
            &mut design.neutral,
            &mut design.primary,
            &mut design.secondary,
            &mut design.muted,
            &mut design.accent,
            &mut design.destructive,
            &mut design.info,
            &mut design.success,
            &mut design.warning,
            &mut design.card,
            &mut design.popover,
            &mut design.code,
        ] {
            *palette = palette.scale_alpha(opacity);
        }
        design.sidebar = design.sidebar.scale_alpha(opacity);
        design.input = design.input.scale_alpha(opacity);
        if let Some(controls) = &mut design.controls {
            controls.shadow = controls.shadow.scale_alpha(opacity);
            controls.scrim = controls.scrim.scale_alpha(opacity);
            controls.selection = controls.selection.scale_alpha(opacity);
            controls.on_action_hover = controls.on_action_hover.scale_alpha(opacity);
        }
        for color in &mut design.chart {
            *color = color.scale_alpha(opacity);
        }
        Self::new(design)
    }

    /// Resolve a tint to its concrete `Palette`. Returned by value —
    /// `Palette` is `Copy`.
    pub fn tinted(&self, tint: Tint) -> Palette {
        match tint {
            Tint::Neutral => self.design.neutral,
            Tint::Primary => self.design.primary,
            Tint::Secondary => self.design.secondary,
            Tint::Muted => self.design.muted,
            Tint::Accent => self.design.accent,
            Tint::Destructive => self.design.destructive,
            Tint::Info => self.design.info,
            Tint::Success => self.design.success,
            Tint::Warning => self.design.warning,
        }
    }

    pub fn control_radius(&self, nova: f32) -> f32 {
        self.radii.map_or(nova, |radii| radii.control)
    }

    pub fn overlay_radius(&self, nova: f32) -> f32 {
        self.radii.map_or(nova, |radii| radii.overlay)
    }

    pub fn card_radius(&self, nova: f32) -> f32 {
        self.radii.map_or(nova, |radii| radii.card)
    }

    pub fn shadow(&self, alpha: f32) -> crate::Color {
        self.controls.map_or_else(
            || crate::Color::BLACK.alpha(alpha),
            |controls| controls.shadow,
        )
    }

    pub fn focus(&self, alpha: f32) -> crate::Color {
        match self.controls {
            Some(_) => self.neutral.ring,
            None => self.neutral.ring.alpha(alpha),
        }
    }

    pub fn iced_theme(&self) -> &iced_core::Theme {
        &self.design.theme
    }

    /// The global text-selection highlight (nova `selection:bg-primary`,
    /// softened to the same 30% wash text inputs use). In dark mode the
    /// primary is near white, so the wash is thinner to stay dark.
    pub fn selection(&self) -> iced_core::Color {
        if let Some(controls) = self.controls {
            return controls.selection.into();
        }
        let primary = &self.design.primary;
        let alpha = if primary.is_dark { 0.15 } else { 0.3 };
        primary.base.alpha(alpha).into()
    }

    /// The colors behind text a find bar marks: amber behind every match,
    /// thinner on a dark background, and a primary wash behind the active
    /// one. The dark selection wash is too faint to find on a page.
    pub fn marks(&self) -> mark::Style {
        let dark = self.neutral.base.l < 0.5;
        let color = if dark {
            crate::oklch_alpha(0.769, 0.188, 70.08, 0.32)
        } else {
            crate::oklch_alpha(0.905, 0.15, 95.0, 0.75)
        };

        mark::Style {
            color: color.into(),
            active: if dark {
                self.design.primary.base.alpha(0.3).into()
            } else {
                self.selection()
            },
        }
    }
}

impl Deref for Theme {
    type Target = Design;

    fn deref(&self) -> &Design {
        &self.design
    }
}

/// Finalize a configured design: the seed follows its palettes, and the
/// derived iced theme is rebuilt once.
/// `Theme::new` remains the literal constructor for temporary paint overrides.
impl From<Design> for Theme {
    fn from(mut design: Design) -> Self {
        design.seed.background = design.neutral.base.into();
        design.seed.text = design.neutral.foreground.into();
        design.seed.primary = design.primary.base.into();
        design.seed.success = design.success.base.into();
        design.seed.warning = design.warning.base.into();
        design.seed.danger = design.destructive.base.into();
        design.theme = iced_core::Theme::custom(design.name.clone(), design.seed);
        Self::new(design)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}

impl iced_core::theme::Base for Theme {
    fn default(preference: iced_core::theme::Mode) -> Self {
        match preference {
            iced_core::theme::Mode::Light | iced_core::theme::Mode::None => Theme::light(),
            iced_core::theme::Mode::Dark => Theme::dark(),
        }
    }

    fn mode(&self) -> iced_core::theme::Mode {
        let bg = self.design.neutral.base;
        if bg.l < 0.5 {
            iced_core::theme::Mode::Dark
        } else {
            iced_core::theme::Mode::Light
        }
    }

    fn name(&self) -> &str {
        &self.design.name
    }

    fn base(&self) -> iced_core::theme::Style {
        iced_core::theme::Style {
            background_color: self.design.neutral.base.into(),
            text_color: self.design.neutral.foreground.into(),
        }
    }

    fn seed(&self) -> Option<iced_core::theme::palette::Seed> {
        Some(self.design.seed)
    }
}

pub fn is_dark_mode() -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "Dark")
            .unwrap_or(true)
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}
