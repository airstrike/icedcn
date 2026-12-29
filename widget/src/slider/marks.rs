//! Passive rail decorations share the thumbs' continuous coordinate system.
use std::ops::RangeInclusive;

use crate::core::gradient::Linear;
use crate::core::renderer::Quad;
use crate::core::{Background, Color, Degrees, Pixels, Rectangle, Renderer};
use icedcn_core::Orientation;

use super::widget::Geometry;

/// A tick centered on the thumb's path. It does not change the selectable values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marker {
    position: f32,
    color: Color,
    width: f32,
    length: f32,
}

impl Marker {
    /// Place a tick at a continuous fraction of the range, independent of step size.
    /// Positions outside 0..=1 are omitted.
    pub fn new(position: f32, color: impl Into<Color>) -> Self {
        Self {
            position,
            color: color.into(),
            width: 2.0,
            length: 16.0,
        }
    }

    /// Set the tick's thickness in logical pixels.
    #[must_use]
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into().0;
        self
    }

    /// Set the length across the track, clipped to the slider bounds.
    #[must_use]
    pub fn length(mut self, length: impl Into<Pixels>) -> Self {
        self.length = length.into().0;
        self
    }

    fn bounds(&self, geometry: Geometry) -> Option<Rectangle> {
        if !(0.0..=1.0).contains(&self.position) || !positive(self.width) || !positive(self.length)
        {
            return None;
        }
        let center = geometry.center(self.position);
        let (width, height) = match geometry.orientation {
            Orientation::Horizontal => (self.width, self.length),
            Orientation::Vertical => (self.length, self.width),
        };
        geometry.bounds.intersection(&Rectangle {
            x: center.x - width / 2.0,
            y: center.y - height / 2.0,
            width,
            height,
        })
    }

    pub(super) fn draw(&self, renderer: &mut impl Renderer, geometry: Geometry, alpha: f32) {
        if let Some(bounds) = self.bounds(geometry) {
            renderer.fill_quad(
                Quad {
                    bounds,
                    ..Quad::default()
                },
                self.color.scale_alpha(alpha),
            );
        }
    }
}

/// A rail overlay. Its ends are fractions of the full slider range.
/// The pattern stays in place while the thumb moves.
#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    range: RangeInclusive<f32>,
    color: Color,
    over_fill: Option<Color>,
    hatch: Option<Hatch>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Hatch {
    spacing: f32,
    width: f32,
}

impl Segment {
    /// Paint the supplied interval with one color. Empty ranges and ranges
    /// outside 0..=1 are omitted. A segment reaching 0 or 1 covers that end of the rail.
    pub fn solid(range: RangeInclusive<f32>, color: impl Into<Color>) -> Self {
        Self {
            range,
            color: color.into(),
            over_fill: None,
            hatch: None,
        }
    }

    /// Draw diagonal stripes with transparent gaps over the supplied interval.
    pub fn hatched(range: RangeInclusive<f32>, color: impl Into<Color>) -> Self {
        Self {
            hatch: Some(Hatch {
                spacing: 6.0,
                width: 2.0,
            }),
            ..Self::solid(range, color)
        }
    }

    /// Give the part inside the slider's filled range a contrasting color.
    #[must_use]
    pub fn over_fill(mut self, color: impl Into<Color>) -> Self {
        self.over_fill = Some(color.into());
        self
    }

    /// Set the distance between stripe starts along the track. The minimum is one logical pixel.
    #[must_use]
    pub fn spacing(mut self, spacing: impl Into<Pixels>) -> Self {
        if let Some(hatch) = &mut self.hatch {
            hatch.spacing = spacing.into().0;
        }
        self
    }

    /// Set the stripe width along the track in logical pixels. At or above the spacing, it is solid.
    #[must_use]
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        if let Some(hatch) = &mut self.hatch {
            hatch.width = width.into().0;
        }
        self
    }

    // Split in screen coordinates. The filled range may start at a second
    // thumb, and the vertical axis increases from bottom to top.
    fn pieces(
        &self,
        geometry: Geometry,
        filled: Rectangle,
        mut paint: impl FnMut(Rectangle, Color),
    ) {
        let (start, end) = (*self.range.start(), *self.range.end());
        if !(0.0 <= start && start < end && end <= 1.0) {
            return;
        }
        let point = |at| {
            if at == 0.0 || at == 1.0 {
                geometry.track(at)
            } else {
                geometry.center(at)
            }
        };
        let (from, to) = (point(start), point(end));
        let (low, high, left, right) = match geometry.orientation {
            Orientation::Horizontal => (from.x, to.x, filled.x, filled.x + filled.width),
            Orientation::Vertical => (to.y, from.y, filled.y, filled.y + filled.height),
        };
        let mut emit = |a, b, color| {
            if a < b {
                let clip = match geometry.orientation {
                    Orientation::Horizontal => Rectangle {
                        x: a,
                        width: b - a,
                        ..filled
                    },
                    Orientation::Vertical => Rectangle {
                        y: a,
                        height: b - a,
                        ..filled
                    },
                };
                paint(clip, color);
            }
        };
        if let Some(color) = self.over_fill
            && left < high
            && right > low
            && left < right
        {
            emit(low, left, self.color);
            emit(low.max(left), high.min(right), color);
            emit(right, high, self.color);
        } else {
            emit(low, high, self.color);
        }
    }

    pub(super) fn draw(
        &self,
        renderer: &mut impl Renderer,
        geometry: Geometry,
        rail: Quad,
        filled: Rectangle,
        alpha: f32,
    ) {
        // Clip the same full-length quad for each ink. The rounded ends and
        // stripe phase stay fixed as the thumb crosses the segment.
        let quad = Quad {
            border: rail.border.width(0.0),
            ..rail
        };
        self.pieces(geometry, filled, |clip, color| {
            let color = color.scale_alpha(alpha);
            let background = match self.hatch {
                Some(hatch) => hatch.background(rail.bounds, color),
                None => Some(Background::Color(color)),
            };
            if let Some(background) = background {
                renderer.with_layer(clip, |renderer| renderer.fill_quad(quad, background));
            }
        });
    }
}

fn positive(value: f32) -> bool {
    value.is_finite() && value > 0.0
}

impl Hatch {
    fn background(self, bounds: Rectangle, color: Color) -> Option<Background> {
        // At 45 degrees the linear gradient chord spans one long edge
        // measured along the rail. Equal offsets produce hard-edged stripes.
        let span = bounds.width.max(bounds.height);
        if !positive(span) || !positive(self.spacing) || !positive(self.width) {
            return None;
        }
        let spacing = self.spacing.max(1.0);
        if self.width >= spacing {
            return Some(color.into());
        }
        let clear = color.scale_alpha(0.0);
        let mut gradient = Linear::new(Degrees(135.0));
        for i in 0..(span / spacing).ceil() as usize {
            let start = i as f32 * spacing;
            let end = ((start + self.width) / span).min(1.0);
            gradient = gradient
                .add_stop(start / span, clear)
                .add_stop(start / span, color)
                .add_stop(end, color)
                .add_stop(end, clear);
        }
        Some(gradient.into())
    }
}
