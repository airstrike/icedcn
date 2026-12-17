//! Round dot coverage for both literal and spatial Braille in software.

use std::array;
use std::ops::Range;

use iced_core::{Point, Size};

/// Position and activation criteria within one cell.
pub struct Dot {
    pub center: Point,
    pub bit: u32,
    pub threshold: f32,
    columns: Range<u32>,
    rows: Range<u32>,
    radius: f32,
}

/// Match the row-major positions, Unicode bits and dither ranks in glyphs.wgsl.
pub fn dots(cell: Size<u32>) -> [Dot; 8] {
    let width = cell.width as f32 * 0.5;
    let height = cell.height as f32 * 0.25;
    // A pixel belongs to the interval containing its center.
    let span = |i: u32, pitch: f32| {
        let edge = |n: u32| (n as f32 * pitch - 0.5).ceil() as u32;
        edge(i)..edge(i + 1)
    };
    array::from_fn(|i| {
        let column = i as u32 % 2;
        let row = i as u32 / 2;
        Dot {
            center: Point::new((column as f32 + 0.5) * width, (row as f32 + 0.5) * height),
            bit: 1 << [0, 3, 1, 4, 2, 5, 6, 7][i],
            threshold: [1.0, 5.0, 7.0, 3.0, 2.0, 6.0, 8.0, 4.0][i] / 9.0,
            columns: span(column, width),
            rows: span(row, height),
            radius: 0.36 * width.min(height),
        }
    })
}

impl Dot {
    /// One physical pixel of antialiasing around the circumference.
    pub fn paint(&self, clip: Size<u32>, mut paint: impl FnMut(u32, u32, u8)) {
        for y in self.rows.start..self.rows.end.min(clip.height) {
            for x in self.columns.start..self.columns.end.min(clip.width) {
                let pixel = Point::new(x as f32 + 0.5, y as f32 + 0.5);
                let coverage = (self.radius + 0.5 - self.center.distance(pixel)).clamp(0.0, 1.0);
                paint(x, y, (coverage * 255.0).round() as u8);
            }
        }
    }
}
