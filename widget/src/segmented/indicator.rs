//! One moving surface below the segment labels, in track-local coordinates.

use crate::animation;
use iced_core::animation::Easing;
use iced_core::renderer::Quad;
use iced_core::time::{Duration, Instant};
use iced_core::widget::Id;
use iced_core::{
    Animation, Border, Event, Point, Rectangle, Renderer as _, Shadow, Shell, Vector, border,
    window,
};
use iced_widget::Renderer;
use icedcn_core::{Color, Theme, radius};

const DURATION: Duration = Duration::from_millis(170);

fn surface(theme: &Theme) -> Color {
    if theme.neutral.is_dark {
        theme.muted.base
    } else if theme.controls.is_some() {
        // Resolved designs provide a stronger surface with checked label contrast.
        theme.secondary.base
    } else {
        theme.muted.base.darken(0.06)
    }
}

pub(super) fn track(renderer: &mut Renderer, theme: &Theme, bounds: Rectangle) {
    let fill = surface(theme);
    let mut edge = border::rounded(theme.control_radius(radius::MD) + 2.0);
    if !theme.neutral.is_dark {
        edge.width = theme.controls.map_or(1.0, |controls| controls.edge);
        edge.color = theme.neutral.foreground.scale_alpha(0.13).over(fill).into();
    }
    renderer.fill_quad(
        Quad {
            bounds,
            border: edge,
            ..Quad::default()
        },
        fill,
    );
}

pub(super) fn divider(renderer: &mut Renderer, theme: &Theme, left: Rectangle) {
    let height = left.height * 0.55;
    renderer.fill_quad(
        Quad {
            bounds: Rectangle {
                x: left.x + left.width - 0.5,
                y: left.center_y() - height / 2.0,
                width: 1.0,
                height,
            },
            snap: true,
            ..Quad::default()
        },
        theme.neutral.foreground.scale_alpha(0.16),
    );
}

#[derive(Default)]
pub(super) struct Indicator {
    selected: Option<Id>,
    current: Rectangle,
    target: Rectangle,
    glide: Option<(Rectangle, Animation<bool>)>,
}

impl Indicator {
    pub(super) fn target(&mut self, id: &Id, bounds: Rectangle, animate: bool) {
        let same = self.selected.as_ref() == Some(id);
        if same && self.target == bounds && animate {
            return;
        }

        // Reflow snaps to the new bounds. A new selection starts wherever
        // the previous frame left the pill, even partway through a glide.
        let same_row = self.current.y == bounds.y && self.current.height == bounds.height;
        if animate && !same && same_row && self.selected.is_some() && self.current != bounds {
            let progress = Animation::new(false)
                .duration(DURATION)
                .easing(Easing::Custom(animation::ease_out));
            self.glide = Some((self.current, progress));
        } else {
            self.current = bounds;
            self.glide = None;
        }
        self.selected = Some(id.clone());
        self.target = bounds;
    }

    pub(super) fn update<Message>(&mut self, event: &Event, shell: &mut Shell<'_, Message>) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && self.advance(*now)
        {
            shell.request_redraw();
        }
    }

    fn advance(&mut self, now: Instant) -> bool {
        let Some((from, progress)) = &mut self.glide else {
            return false;
        };
        if !progress.value() {
            progress.go_mut(true, now);
        }
        if !progress.is_animating(now) {
            self.current = self.target;
            self.glide = None;
            return false;
        }
        let t = progress.interpolate(0.0, 1.0, now);
        self.current = Rectangle {
            x: from.x + (self.target.x - from.x) * t,
            width: from.width + (self.target.width - from.width) * t,
            ..self.target
        };
        true
    }

    pub(super) fn draw(&self, renderer: &mut Renderer, theme: &Theme, origin: Point) {
        if self.selected.is_none() {
            return;
        }
        let dark = theme.neutral.is_dark;
        let fill = if dark {
            theme.muted.base.lighten(0.13)
        } else {
            theme.neutral.base
        };
        let edge = if dark {
            theme.neutral.foreground.scale_alpha(0.13)
        } else {
            theme
                .neutral
                .foreground
                .scale_alpha(0.18)
                .over(surface(theme))
        };
        renderer.fill_quad(
            Quad {
                bounds: self.current + (origin - Point::ORIGIN),
                border: Border {
                    radius: theme.control_radius(radius::MD).into(),
                    width: 1.0,
                    color: edge.into(),
                },
                shadow: Shadow {
                    color: theme.shadow(if dark { 0.32 } else { 0.13 }).into(),
                    offset: Vector::new(0.0, 1.0),
                    blur_radius: 3.0,
                },
                snap: false,
            },
            fill,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glide_reverses_from_current_bounds_and_reflow_snaps() {
        let mut pill = Indicator::default();
        let (a, b) = (Id::new("a"), Id::new("b"));
        let left = Rectangle {
            x: 2.0,
            y: 2.0,
            width: 46.0,
            height: 26.0,
        };
        let right = Rectangle {
            x: 48.0,
            width: 80.0,
            ..left
        };
        let now = Instant::now();
        pill.target(&a, left, true);
        assert_eq!(pill.current, left);
        pill.target(&b, right, true);
        assert!(pill.advance(now));
        pill.target(&b, right, true);
        let middle = now + DURATION / 2;
        assert!(pill.advance(middle));
        let halfway = pill.current;
        assert!(left.x < halfway.x && halfway.x < right.x);
        assert!(left.width < halfway.width && halfway.width < right.width);
        pill.target(&a, left, true);
        assert!(pill.advance(middle));
        assert_eq!(pill.current, halfway);
        assert!(!pill.advance(middle + DURATION));
        assert_eq!(pill.current, left);
        pill.target(&a, right, true);
        assert_eq!(pill.current, right);
        pill.target(&b, left, false);
        assert_eq!(pill.current, left);
        let wrapped = Rectangle { y: 28., ..left };
        pill.target(&a, wrapped, true);
        assert_eq!(pill.current, wrapped);
        assert!(!pill.advance(middle));
    }
}
