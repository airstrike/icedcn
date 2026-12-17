//! Immutable, alpha-weighted image samples.

use std::array;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use iced_core::Size;

/// An immutable image with one GPU cache identity across clones.
#[derive(Debug, Clone)]
pub struct Source {
    id: u64,
    size: Size<u32>,
    pixels: Arc<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Image dimensions must be between 1 and 2048, received {0:?}")]
    Dimensions(Size<u32>),
    #[error("Expected {expected} RGBA bytes, received {actual}")]
    Length { expected: usize, actual: usize },
}

impl Source {
    /// Prepares tightly packed straight sRGB RGBA8 for bilinear sampling.
    ///
    /// # Errors
    /// Rejects zero or oversized dimensions and inconsistent byte lengths.
    pub fn from_rgba(
        size: impl Into<Size<u32>>,
        pixels: impl Into<Vec<u8>>,
    ) -> Result<Self, Error> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let size: Size<u32> = size.into();
        if !(1..=2048).contains(&size.width) || !(1..=2048).contains(&size.height) {
            return Err(Error::Dimensions(size));
        }
        let mut pixels = pixels.into();
        let expected = (size.width * size.height * 4) as usize;
        if pixels.len() != expected {
            return Err(Error::Length {
                expected,
                actual: pixels.len(),
            });
        }
        for pixel in pixels.chunks_exact_mut(4) {
            let alpha = u16::from(pixel[3]);
            for channel in &mut pixel[..3] {
                *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
            }
        }
        Ok(Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            size,
            pixels: Arc::new(pixels),
        })
    }

    pub(super) fn id(&self) -> u64 {
        self.id
    }

    pub(super) fn size(&self) -> Size<u32> {
        self.size
    }

    pub(super) fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Mirrors a clamp-to-edge linear sampler, returning straight color.
    pub(super) fn sample(&self, u: f32, v: f32) -> Option<[f32; 4]> {
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return None;
        }
        let axis = |position: f32, length: u32| {
            let p = (position * length as f32 - 0.5).clamp(0.0, (length - 1) as f32);
            let start = p as u32;
            (start, (start + 1).min(length - 1), p.fract())
        };
        let (left, right, dx) = axis(u, self.size.width);
        let (top, bottom, dy) = axis(v, self.size.height);
        let read = |x, y, channel| {
            let offset = (y * self.size.width + x) * 4u32;
            f32::from(self.pixels[offset as usize + channel])
        };
        let [r, g, b, a] = array::from_fn(|channel| {
            let row = |y| read(left, y, channel) * (1.0 - dx) + read(right, y, channel) * dx;
            row(top) * (1.0 - dy) + row(bottom) * dy
        });
        if a == 0.0 {
            None
        } else {
            Some([r / a, g / a, b / a, a / 255.0])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transparent_colors_do_not_bleed() {
        let source = Source::from_rgba([2, 1], [255, 0, 0, 255, 0, 0, 255, 0]).unwrap();
        assert_eq!(source.sample(0.5, 0.5), Some([1.0, 0.0, 0.0, 0.5]));
        assert_eq!(source.sample(1.0, 0.5), None);
        assert_eq!(source.clone().id(), source.id());
    }

    #[test]
    fn invalid_dimensions_fail_before_indexing() {
        for size in [[0, 1], [2048, 2049], [u32::MAX, u32::MAX]] {
            assert!(matches!(
                Source::from_rgba(size, []),
                Err(Error::Dimensions(_))
            ));
        }
        assert!(matches!(
            Source::from_rgba([1, 1], [0; 3]),
            Err(Error::Length { .. })
        ));
    }
}
