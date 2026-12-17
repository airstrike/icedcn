//! Geometry shared by ordinary rich text and Markdown paragraphs.
use super::Runs;
use crate::core::{Color, Point, Rectangle, Vector, mouse, renderer, text};
use iced_graphics::text::{Paragraph, cosmic_text, font_system};
use icedcn_core::Theme;

use std::any::Any;

#[derive(Default)]
pub struct Layout {
    pub themed: bool,
    pub links: Vec<(usize, Rectangle)>,
    highlights: Vec<(usize, renderer::Quad)>,
    strokes: Vec<Stroke>,
}

struct Stroke {
    span: usize,
    link: Option<usize>,
    bounds: Rectangle,
    opacity: f32,
}

impl Layout {
    pub fn hit(&self, cursor: mouse::Cursor, anchor: Point, viewport: &Rectangle) -> Option<usize> {
        if !cursor.is_over(*viewport) {
            return None;
        }
        let point = cursor.position_from(anchor)?;
        self.links
            .iter()
            .find(|(_, bounds)| bounds.contains(point))
            .map(|(i, _)| *i)
    }

    pub fn draw(
        &self,
        renderer: &mut impl renderer::Renderer,
        theme: &Theme,
        offset: Vector,
        color: Color,
        hovered: Option<usize>,
        runs: &Runs,
    ) {
        for &(i, mut quad) in &self.highlights {
            quad.bounds += offset;
            let background = runs.paint[i]
                .background
                .map(|token| token.resolve(theme).into())
                .or_else(|| {
                    runs.spans[i]
                        .highlight
                        .as_ref()
                        .map(|h| h.background.clone())
                })
                .unwrap_or(Color::TRANSPARENT.into());
            renderer.fill_quad(quad, background);
        }
        let scale = renderer.scale().map_or(1., renderer::Scale::total);
        for stroke in &self.strokes {
            let opacity = if stroke.link.is_some() && stroke.link == hovered {
                1.
            } else {
                stroke.opacity
            };
            let ink = runs.paint[stroke.span]
                .color(theme)
                .or(runs.spans[stroke.span].color)
                .unwrap_or(color);
            // The software renderer ignores Quad::snap.
            let mut bounds = stroke.bounds + offset;
            bounds.y = (bounds.y * scale).round() / scale;
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    snap: true,
                    ..Default::default()
                },
                ink.scale_alpha(opacity),
            );
        }
    }
}

pub fn layout(paragraph: &(impl text::Paragraph + 'static), runs: &Runs) -> Layout {
    let mut result = Layout::default();
    let mut underline = false;
    for (i, span) in runs.spans.iter().enumerate() {
        let paint = runs.paint[i];
        result.themed |= paint.color.is_some();
        underline |= span.underline || span.link.is_some();
        if span.highlight.is_some() || paint.background.is_some() {
            let regions = paragraph.span_bounds(i);
            for (line, region) in regions.iter().enumerate() {
                let mut padding = span.padding;
                let mut border = span
                    .highlight
                    .as_ref()
                    .map(|h| h.border)
                    .unwrap_or_default();
                if line > 0 {
                    padding.left = 0.;
                    border.radius.top_left = 0.;
                    border.radius.bottom_left = 0.;
                }
                if line + 1 < regions.len() {
                    padding.right = 0.;
                    border.radius.top_right = 0.;
                    border.radius.bottom_right = 0.;
                }
                result.highlights.push((
                    i,
                    renderer::Quad {
                        bounds: region.expand(padding),
                        border,
                        ..Default::default()
                    },
                ));
            }
        }
        if span.strikethrough {
            for bounds in paragraph.decoration_bounds(i, text::Decoration::Strikethrough) {
                result.strokes.push(Stroke {
                    span: i,
                    link: None,
                    bounds,
                    opacity: 1.,
                });
            }
        }
    }
    if underline {
        // iced's GPU and CPU renderers share the same shaped buffer. A
        // custom renderer can still supply its own decoration rectangles.
        if let Some(shaped) = (paragraph as &dyn Any).downcast_ref::<Paragraph>() {
            underlines(
                shaped.buffer(),
                paragraph.hint_factor().unwrap_or(1.),
                runs,
                &mut result,
            );
        } else {
            for (i, span) in runs.spans.iter().enumerate() {
                let link = span.link.as_ref().map(|_| i);
                if link.is_some() {
                    result
                        .links
                        .extend(paragraph.span_bounds(i).into_iter().map(|b| (i, b)));
                }
                if span.underline {
                    for bounds in paragraph.decoration_bounds(i, text::Decoration::Underline) {
                        result.strokes.push(Stroke {
                            span: i,
                            link,
                            bounds,
                            opacity: runs.paint[i].underline_opacity,
                        });
                    }
                }
            }
        }
    }
    result
}

const OFFSET: f32 = 1.0;
const THICKNESS: f32 = 1.0;
const CLEARANCE: f32 = 1.0;

fn underlines(buffer: &cosmic_text::Buffer, scale: f32, runs: &Runs, result: &mut Layout) {
    let mut cache = cosmic_text::SwashCache::new();
    let mut fonts = font_system().write().expect("font system");
    for run in buffer.layout_runs() {
        for glyphs in run.glyphs.chunk_by(|a, b| a.metadata == b.metadata) {
            let i = glyphs[0].metadata;
            let span = &runs.spans[i];
            if !span.underline && span.link.is_none() {
                continue;
            }
            let mut left = f32::INFINITY;
            let mut right = f32::NEG_INFINITY;
            let mut gaps = Vec::new();
            for glyph in glyphs {
                left = left.min(glyph.x / scale);
                right = right.max((glyph.x + glyph.w) / scale);
                if span.underline
                    && runs.paint[i].skip_ink
                    && let Some(gap) = ink(glyph, scale, &mut cache, fonts.raw())
                {
                    gaps.push(gap);
                }
            }
            let link = span.link.as_ref().map(|_| {
                // A link can wrap or contain multiple runs of emphasis.
                let mut first = i;
                while first > 0 && runs.spans[first - 1].link == span.link {
                    first -= 1;
                }
                result.links.push((
                    first,
                    Rectangle {
                        x: left,
                        y: run.line_top / scale,
                        width: right - left,
                        height: run.line_height / scale,
                    },
                ));
                first
            });
            if !span.underline {
                continue;
            }
            gaps.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let mut x = left;
            for (start, end) in gaps.into_iter().chain([(right, right)]) {
                let width = start.min(right) - x;
                if width >= 1. {
                    let bounds = Rectangle {
                        x,
                        y: run.line_y / scale + OFFSET,
                        width,
                        height: THICKNESS,
                    };
                    result.strokes.push(Stroke {
                        span: i,
                        link,
                        bounds,
                        opacity: runs.paint[i].underline_opacity,
                    });
                }
                x = x.max(end);
            }
        }
    }
}

// Rasterize at twice logical resolution so even a thin stroke counts.
// Only ink crossing the underline matters, not the whole glyph box.
fn ink(
    glyph: &cosmic_text::LayoutGlyph,
    scale: f32,
    cache: &mut cosmic_text::SwashCache,
    fonts: &mut cosmic_text::FontSystem,
) -> Option<(f32, f32)> {
    const SAMPLES: f32 = 2.0;
    let band = (OFFSET * SAMPLES) as i32..((OFFSET + THICKNESS) * SAMPLES) as i32;
    let physical = glyph.physical((0., 0.), SAMPLES / scale);
    let mut left = f32::INFINITY;
    let mut right = f32::NEG_INFINITY;
    cache.with_pixels(
        fonts,
        physical.cache_key,
        cosmic_text::Color::rgb(255, 255, 255),
        |x, y, color| {
            if color.a() > 24 && band.contains(&(physical.y + y)) {
                let x = (physical.x + x) as f32 / SAMPLES;
                left = left.min(x - CLEARANCE);
                right = right.max(x + SAMPLES.recip() + CLEARANCE);
            }
        },
    );
    (left < right).then_some((left, right))
}
