//! Easing functions for widget transitions. Buttons and progress bars use a 150 ms cubic Bézier
//! transition. Accordion bodies use [`ease_out`] over 200 ms. Floating surfaces fade with
//! [`Fade`], on nova's timings.

use std::time::Duration;

use iced_core::animation::Easing;
use iced_core::time::Instant;
use iced_core::{Animation, Background};

/// How long a popover or hover card fades: nova's `duration-100` on
/// `cn-popover-content` and `cn-hover-card-content`.
pub const POPOVER: Duration = Duration::from_millis(100);

/// How long a tooltip fades: nova's `cn-tooltip-content` names no
/// duration, so tw-animate-css's `animate-in` default, 150 ms, applies.
pub const TOOLTIP: Duration = Duration::from_millis(150);

/// The background between `off` and `on` as `animation` runs. Colors blend. A gradient has
/// nothing to blend with, so the background is the one the animation is heading for.
pub(crate) fn background(
    animation: &Animation<bool>,
    off: Background,
    on: Background,
    now: Instant,
) -> Background {
    match (off, on) {
        (Background::Color(off), Background::Color(on)) => {
            animation.interpolate(off, on, now).into()
        }
        (_, on) if animation.value() => on,
        (off, _) => off,
    }
}

/// Evaluate a cubic-bezier curve at parameter `x`.
///
/// Control points: P0=(0,0), P1=(x1,y1), P2=(x2,y2), P3=(1,1).
/// Uses Newton's method to find the `t` parameter for the given `x`,
/// then evaluates `y` at that parameter.
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }

    // Find t for the given x using Newton's method
    let mut t = x;
    for _ in 0..8 {
        let t2 = t * t;
        let t3 = t2 * t;
        // B(t) for x = 3(1-t)²t·x1 + 3(1-t)t²·x2 + t³
        let bx = 3.0 * (1.0 - t) * (1.0 - t) * t * x1 + 3.0 * (1.0 - t) * t2 * x2 + t3;
        // B'(t) for x
        let dbx = 3.0 * (1.0 - t) * (1.0 - t) * x1
            + 6.0 * (1.0 - t) * t * (x2 - x1)
            + 3.0 * t2 * (1.0 - x2);
        if dbx.abs() < 1e-6 {
            break;
        }
        t -= (bx - x) / dbx;
        t = t.clamp(0.0, 1.0);
    }

    // Evaluate y at t
    let t2 = t * t;
    let t3 = t2 * t;
    3.0 * (1.0 - t) * (1.0 - t) * t * y1 + 3.0 * (1.0 - t) * t2 * y2 + t3
}

/// The cubic Bézier ease-out curve `(0, 0, 0.58, 1)` used for accordion height changes.
pub fn ease_out(t: f32) -> f32 {
    cubic_bezier(0.0, 0.0, 0.58, 1.0, t)
}

/// CSS's `ease`, `cubic-bezier(0.25, 0.1, 0.25, 1)`: tw-animate-css's
/// default for `animate-in` and `animate-out`, which nova's floating
/// surfaces use.
pub fn ease(t: f32) -> f32 {
    cubic_bezier(0.25, 0.1, 0.25, 1.0, t)
}

/// A surface fading in when shown and out when hidden, with its opacity
/// advanced on each redraw so drawing only reads it.
#[derive(Debug, Clone)]
pub struct Fade {
    timeline: Animation<bool>,
    opacity: f32,
}

impl Fade {
    /// A hidden surface that fades over `duration` with [`ease`].
    pub fn new(duration: Duration) -> Self {
        Self {
            timeline: Animation::new(false)
                .easing(Easing::Custom(ease))
                .duration(duration),
            opacity: 0.0,
        }
    }

    /// A surface already fully shown, which fades over `duration` once
    /// hidden.
    pub fn shown(duration: Duration) -> Self {
        Self {
            timeline: Animation::new(true)
                .easing(Easing::Custom(ease))
                .duration(duration),
            opacity: 1.0,
        }
    }

    /// Fade toward `shown` from `now`. Asking for the state it is already
    /// heading to changes nothing.
    pub fn show(&mut self, shown: bool, now: Instant) {
        if self.timeline.value() != shown {
            self.timeline.go_mut(shown, now);
        }
    }

    /// Advance the opacity to `now`. Returns whether the fade still runs,
    /// so the caller asks for another frame.
    pub fn advance(&mut self, now: Instant) -> bool {
        self.opacity = self.timeline.interpolate(0.0, 1.0, now);
        self.timeline.is_animating(now)
    }

    /// The surface's opacity as of the last [`advance`](Self::advance).
    pub fn opacity(&self) -> f32 {
        self.opacity
    }

    /// Whether the surface is shown or still fading out.
    pub fn is_visible(&self) -> bool {
        self.timeline.value() || self.opacity > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_core::{Color, gradient};

    #[test]
    fn a_fade_runs_from_hidden_to_shown_and_back() {
        let start = Instant::now();
        let mut fade = Fade::new(POPOVER);
        assert!(!fade.advance(start));
        assert_eq!(fade.opacity(), 0.0);
        assert!(!fade.is_visible());

        fade.show(true, start);
        assert!(fade.is_visible());
        assert!(fade.advance(start + POPOVER / 2));
        let halfway = fade.opacity();
        assert!(halfway > 0.0 && halfway < 1.0, "{halfway}");
        assert!(!fade.advance(start + POPOVER));
        assert_eq!(fade.opacity(), 1.0);

        let leave = start + POPOVER * 2;
        fade.show(false, leave);
        assert!(
            fade.is_visible(),
            "a hiding surface stays while it fades out"
        );
        assert!(!fade.advance(leave + POPOVER));
        assert!(!fade.is_visible());
    }

    #[test]
    fn ease_matches_css() {
        assert_eq!(ease(0.0), 0.0);
        assert_eq!(ease(1.0), 1.0);
        // CSS `ease` is ahead of linear at its midpoint.
        assert!(ease(0.5) > 0.75, "{}", ease(0.5));
    }

    /// A transition that starts now, and the middle of it.
    fn halfway(from: bool) -> (Animation<bool>, Instant) {
        let start = Instant::now();
        let animation = Animation::new(from).duration(TOOLTIP).go(!from, start);
        (animation, start + TOOLTIP / 2)
    }

    #[test]
    fn a_gradient_stays_while_a_background_fades() {
        let gradient = |color| {
            let linear = gradient::Linear::new(0.0).add_stop(0.0, color);
            Background::from(linear)
        };
        let (off, on) = (gradient(Color::BLACK), gradient(Color::WHITE));
        let color = Background::Color(Color::WHITE);
        for (off, on) in [(&off, &off), (&off, &on), (&color, &on), (&off, &color)] {
            for (from, target) in [(false, on), (true, off)] {
                let (animation, now) = halfway(from);
                assert!(animation.is_animating(now));
                assert_eq!(
                    &background(&animation, off.clone(), on.clone(), now),
                    target
                );
            }
        }
    }

    #[test]
    fn colors_blend_while_a_background_fades() {
        let (animation, now) = halfway(false);
        let blend = background(&animation, Color::BLACK.into(), Color::WHITE.into(), now);
        let Background::Color(gray) = blend else {
            panic!("not a color: {blend:?}");
        };
        assert!(gray.r > 0.1 && gray.r < 0.9, "{gray:?}");
    }
}
