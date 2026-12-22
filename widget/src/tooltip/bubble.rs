//! The panel of a hint and its arrow, painted as one shape.
//!
//! iced draws the arrow of an anchored surface in a single color, which is all
//! a borderless panel on a solid ground needs. With a border or a gradient the
//! outline has to run around both, so the arrow and the part of the panel it
//! grows out of are painted here, pixel by pixel. Nothing is painted twice, so
//! translucent colors, and any color during a fade, stay even.
use iced_core::gradient::{Gradient, Stops};
use iced_core::renderer::{self, Headless as _, Renderer as _};
use iced_core::{Background, Border, Color, Point, Rectangle, Size, Vector};
use iced_widget::anchored::{Placement, Position, Side};
use iced_widget::{Renderer, container};
use icedcn_core::Theme;
use icedcn_core::theme::container::Style;

/// The arrow's width along the panel, and its height toward the trigger.
pub(super) const ARROW: Size = Size::new(10., 5.);

/// The scale to paint for when the renderer has no hint of it, as headless
/// ones don't. iced's snapshots are taken at this scale.
const UNKNOWN_SCALE: f32 = 2.;

/// The color of an arrow that iced can draw by itself, if it can.
pub(super) fn solid(style: &Style) -> Option<Color> {
    if style.border.width > 0. {
        return None;
    }
    match style.background.clone().map(Background::from) {
        None => Some(Color::TRANSPARENT),
        Some(Background::Color(color)) => Some(color),
        Some(Background::Gradient(_)) => None,
    }
}

/// What is left of a panel's style for its container to draw.
pub(super) fn panel(style: Style) -> Style {
    if solid(&style).is_some() {
        return style;
    }
    Style {
        text_color: style.text_color,
        ..Style::default()
    }
}

/// How the panel of an open hint looks, and what it is placed by.
#[derive(Clone, Copy)]
pub(super) struct Bubble {
    pub(super) style: fn(&Theme) -> Style,
    pub(super) position: Position,
    pub(super) anchor: Rectangle,
    pub(super) window: Size,
}

impl Bubble {
    /// Paint what the panel's container leaves out, with `content` on top.
    pub(super) fn draw(
        self,
        renderer: &mut Renderer,
        theme: &Theme,
        bounds: Rectangle,
        content: impl FnOnce(&mut Renderer),
    ) {
        let style = (self.style)(theme);
        if solid(&style).is_some() {
            return content(renderer);
        }
        let window = Rectangle::with_size(self.window);
        let placement = self.position.place(self.anchor, bounds.size(), window);
        let style = container::Style::from(style);
        let background = style.background.unwrap_or(Color::TRANSPARENT.into());
        let quad = renderer::Quad {
            bounds,
            border: style.border,
            shadow: style.shadow,
            snap: style.snap,
        };
        let Some(center) = placement.arrow() else {
            renderer.fill_quad(quad, background);
            return content(renderer);
        };

        let scale = renderer
            .scale()
            .map_or(UNKNOWN_SCALE, renderer::Scale::total);
        let outline = Outline::new(&quad, placement, center, scale);
        let joint = outline.joint();
        let spread = 2. * quad.shadow.blur_radius
            + quad.shadow.offset.x.abs().max(quad.shadow.offset.y.abs())
            + 1.;
        for part in around(joint, bounds.expand(spread)) {
            renderer.with_layer(part, |renderer| {
                renderer.fill_quad(quad, background.clone());
            });
        }
        // The software renderer lays a border over the ground, and wgpu puts
        // it in the ground's place.
        let software = renderer.name() == "vello_cpu";
        renderer.with_layer(joint, |renderer| {
            if quad.shadow.color.a > 0. {
                let shadow = renderer::Quad {
                    border: Border {
                        radius: quad.border.radius,
                        ..Border::default()
                    },
                    ..quad
                };
                renderer.fill_quad(shadow, Color::TRANSPARENT);
            }
            outline
                .pixels(joint, |bounds, distance| {
                    let ground = ground(&background, outline.bounds, bounds.center(), software);
                    let line = if software {
                        over(quad.border.color, ground)
                    } else {
                        quad.border.color
                    };
                    let inside = 0.5 + (distance + quad.border.width) * scale;
                    let color = if quad.border.width > 0. {
                        mix(ground, line, inside.clamp(0., 1.))
                    } else {
                        ground
                    };
                    color.scale_alpha((0.5 - distance * scale).clamp(0., 1.))
                })
                .for_each(|(bounds, color)| {
                    let run = renderer::Quad {
                        bounds,
                        snap: true,
                        ..renderer::Quad::default()
                    };
                    renderer.fill_quad(run, color);
                });
        });
        // The parent layer is below the ones above.
        renderer.with_layer(window, content);
    }
}

/// The contour around the panel and its arrow.
#[derive(Clone, Copy)]
struct Outline {
    bounds: Rectangle,
    border: Border,
    side: Side,
    /// The middle of the arrow's base, on the panel's edge.
    base: Point,
    scale: f32,
}

impl Outline {
    fn new(quad: &renderer::Quad, placement: Placement, center: f32, scale: f32) -> Self {
        let bounds = if quad.snap {
            (quad.bounds * scale).round() * (1. / scale)
        } else {
            quad.bounds
        };
        let side = placement.side();
        let Rectangle { x, y, .. } = bounds;
        let base = match side {
            Side::Top => Point::new(x + center, y + bounds.height),
            Side::Bottom => Point::new(x + center, y),
            Side::Left => Point::new(x + bounds.width, y + center),
            Side::Right => Point::new(x, y + center),
        };
        Self {
            bounds,
            border: quad.border,
            side,
            base,
            scale,
        }
    }

    /// The way from the panel to the trigger.
    fn outward(&self) -> Vector {
        match self.side {
            Side::Top => Vector::new(0., 1.),
            Side::Bottom => Vector::new(0., -1.),
            Side::Left => Vector::new(1., 0.),
            Side::Right => Vector::new(-1., 0.),
        }
    }

    /// The whole pixels where the contour differs from the panel's own.
    fn joint(&self) -> Rectangle {
        let pixel = 1. / self.scale;
        let reach = ARROW.width / 2. + pixel;
        let radius = <[f32; 4]>::from(self.border.radius)
            .into_iter()
            .fold(0., f32::max)
            .min(self.bounds.width.min(self.bounds.height) / 2.);
        let (before, after) = self.room();
        let depth = if before.min(after) - reach < radius {
            // The arrow takes the place of a rounded corner.
            self.border.width.max(radius)
        } else {
            self.border.width
        } + pixel;

        let outward = self.outward();
        let along = Vector::new(outward.y.abs(), outward.x.abs()) * reach;
        let far = self.base + outward * (ARROW.height + pixel);
        let near = self.base - outward * depth;
        let start = Point::new(
            ((far.x.min(near.x) - along.x) * self.scale).floor(),
            ((far.y.min(near.y) - along.y) * self.scale).floor(),
        );
        let end = Point::new(
            ((far.x.max(near.x) + along.x) * self.scale).ceil(),
            ((far.y.max(near.y) + along.y) * self.scale).ceil(),
        );
        Rectangle::new(start, Size::new(end.x - start.x, end.y - start.y)) * pixel
    }

    /// How far the panel goes on from the arrow's middle, on both sides.
    fn room(&self) -> (f32, f32) {
        let start = self.base - self.bounds.position();
        if self.outward().x == 0. {
            (start.x, self.bounds.width - start.x)
        } else {
            (start.y, self.bounds.height - start.y)
        }
    }

    /// How far a point is outside of the contour, negative on the inside.
    fn distance(&self, point: Point) -> f32 {
        let outward = self.outward();
        let from = point - self.base;
        let height = from.x * outward.x + from.y * outward.y;
        let along = from.x * outward.y.abs() + from.y * outward.x.abs();
        let half = ARROW.width / 2.;
        let slope =
            ((along.abs() - half) * ARROW.height + height * half) / half.hypot(ARROW.height);
        // The slopes go on into the panel, but not out of its sides.
        let (before, after) = self.room();
        let arrow = slope.max(-before - along).max(along - after);
        arrow.min(rounded(self.bounds, self.border.radius.into(), point))
    }

    /// The pixels of `joint` in rows, with neighbors of one color together.
    fn pixels(
        self,
        joint: Rectangle,
        color: impl Fn(Rectangle, f32) -> Color,
    ) -> impl Iterator<Item = (Rectangle, Color)> {
        let pixel = 1. / self.scale;
        let columns = (joint.width * self.scale).round() as usize;
        let rows = (joint.height * self.scale).round() as usize;
        let mut runs: Vec<(Rectangle, Color)> = Vec::new();
        for row in 0..rows {
            let y = joint.y + row as f32 * pixel;
            let mut last = None;
            for column in 0..columns {
                let corner = Point::new(joint.x + column as f32 * pixel, y);
                let bounds = Rectangle::new(corner, Size::new(pixel, pixel));
                let color = color(bounds, self.distance(bounds.center()));
                if last == Some(color)
                    && let Some((run, _)) = runs.last_mut()
                {
                    run.width = corner.x + pixel - run.x;
                } else {
                    runs.push((bounds, color));
                }
                last = Some(color);
            }
        }
        runs.into_iter().filter(|(_, color)| color.a > 0.)
    }
}

/// What is left of `whole` around `hole`.
fn around(hole: Rectangle, whole: Rectangle) -> impl Iterator<Item = Rectangle> {
    let (right, bottom) = (hole.x + hole.width, hole.y + hole.height);
    let (end, floor) = (whole.x + whole.width, whole.y + whole.height);
    [
        (whole.x, whole.y, end, hole.y),
        (whole.x, hole.y, hole.x, bottom),
        (right, hole.y, end, bottom),
        (whole.x, bottom, end, floor),
    ]
    .into_iter()
    .filter(|(left, top, right, bottom)| left < right && top < bottom)
    .map(|(left, top, right, bottom)| {
        Rectangle::new(Point::new(left, top), Size::new(right - left, bottom - top))
    })
}

/// How far a point is outside of a rounded rectangle, as iced's quads have it.
fn rounded(bounds: Rectangle, radii: [f32; 4], point: Point) -> f32 {
    let [top_left, top_right, bottom_right, bottom_left] = radii;
    let from = point - bounds.center();
    let radius = match (from.x > 0., from.y > 0.) {
        (false, false) => top_left,
        (true, false) => top_right,
        (true, true) => bottom_right,
        (false, true) => bottom_left,
    }
    .min(bounds.width.min(bounds.height) / 2.);
    let x = from.x.abs() - bounds.width / 2. + radius;
    let y = from.y.abs() - bounds.height / 2. + radius;
    x.max(y).min(0.) + x.max(0.).hypot(y.max(0.)) - radius
}

/// The panel's background at a point. Past its edge, the edge's goes on.
fn ground(background: &Background, bounds: Rectangle, point: Point, software: bool) -> Color {
    let gradient = match background {
        Background::Color(color) => return *color,
        Background::Gradient(gradient) => gradient,
    };
    let point = Point::new(
        point.x.clamp(bounds.x, bounds.x + bounds.width),
        point.y.clamp(bounds.y, bounds.y + bounds.height),
    );
    let from = |center: Point| {
        let center = Point::new(
            bounds.x + bounds.width * center.x,
            bounds.y + bounds.height * center.y,
        );
        point - center
    };
    let offset = match gradient {
        Gradient::Linear(linear) => {
            let (start, end) = bounds.chord(linear.angle);
            let (axis, from) = (end - start, point - start);
            (from.x * axis.x + from.y * axis.y) / (axis.x * axis.x + axis.y * axis.y)
        }
        Gradient::Radial(radial) => {
            let from = from(radial.center);
            let diagonal = bounds.width.hypot(bounds.height) / 2.;
            from.x.hypot(from.y) / (diagonal * radial.radius)
        }
        Gradient::Conic(conic) => {
            use std::f32::consts::{FRAC_PI_2, TAU};
            let from = from(conic.center);
            ((from.y.atan2(from.x) + FRAC_PI_2 - conic.angle.0) / TAU).rem_euclid(1.)
        }
    };
    shade(gradient.stops(), offset, software)
}

/// The color of a gradient at this offset. wgpu blends stops in linear light.
fn shade(stops: &Stops, offset: f32, software: bool) -> Color {
    let stops = stops.as_slice();
    let next = stops.partition_point(|stop| stop.offset <= offset);
    let (Some(before), Some(after)) = (stops.get(next.saturating_sub(1)), stops.get(next)) else {
        return stops.last().map_or(Color::TRANSPARENT, |stop| stop.color);
    };
    if next == 0 {
        return before.color;
    }
    let part = (offset - before.offset) / (after.offset - before.offset);
    if software {
        mix(before.color, after.color, part)
    } else {
        before.color.mix(after.color, part)
    }
}

/// The color between two, each weighed by its alpha.
fn mix(from: Color, to: Color, part: f32) -> Color {
    let (from_weight, to_weight) = (from.a * (1. - part), to.a * part);
    weigh(from, from_weight, to, to_weight)
}

/// A color on top of another.
fn over(top: Color, below: Color) -> Color {
    weigh(below, below.a * (1. - top.a), top, top.a)
}

fn weigh(a: Color, a_weight: f32, b: Color, b_weight: f32) -> Color {
    let alpha = a_weight + b_weight;
    if alpha <= 0. {
        return Color::TRANSPARENT;
    }
    let channel = |a: f32, b: f32| (a * a_weight + b * b_weight) / alpha;
    Color::from_rgba(
        channel(a.r, b.r),
        channel(a.g, b.g),
        channel(a.b, b.b),
        alpha,
    )
}
