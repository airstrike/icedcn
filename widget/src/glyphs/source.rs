//! Immutable, alpha-weighted image samples and frame timing.

use std::array;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use iced_core::Size;
use iced_core::time::Duration;

/// Maximum number of frames per source.
pub const LIMIT: usize = 120;
const SIDE: u32 = 2048;
const MIN_DELAY: Duration = Duration::from_millis(10);
const MAX_DURATION: Duration = Duration::from_secs(30);

/// An immutable image or clip with one GPU cache identity across clones.
#[derive(Debug, Clone)]
pub struct Source {
    id: u64,
    frames: Arc<Frames>,
    repeat: Repeat,
}

/// Playback after the first pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repeat {
    /// Additional passes. Zero plays the sequence once.
    Finite(u16),
    /// Repeat until playback stops.
    Infinite,
}

/// A bounded RGBA texture filled in frame order.
#[derive(Debug)]
pub struct Frames {
    size: Size<u32>,
    tile: Size<u32>,
    extent: Size<u32>,
    count: usize,
    deadlines: Vec<Duration>,
    pixels: Vec<u8>,
}

/// An invalid frame, duration or texture size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Invalid original or sampled dimensions.
    #[error(
        "Expected nonzero dimensions up to 4 megapixels and a tile up to 2048², received {0:?}"
    )]
    Dimensions(Size<u32>),
    /// Byte length differs from the sampled dimensions at four bytes per pixel.
    #[error("Expected {expected} RGBA bytes, received {actual}")]
    Length { expected: usize, actual: usize },
    /// Frame count outside the supported range.
    #[error("Expected 1–120 frames, received {0}")]
    Count(usize),
    /// More or fewer frames than declared at construction.
    #[error("Expected {expected} frames, received {actual}")]
    Incomplete { expected: usize, actual: usize },
    /// No rectangular packing fits the texture limit.
    #[error("{count} frames of {tile:?} exceed a 2048² texture")]
    Capacity { count: usize, tile: Size<u32> },
    /// Cumulative frame delays exceed 30 seconds.
    #[error("One pass exceeds 30 seconds")]
    Duration,
}

impl Frames {
    /// Allocates at most 16 MiB for 1–120 equally sized frames.
    ///
    /// # Errors
    /// Rejects empty or oversized sequences and invalid dimensions.
    pub fn new(size: impl Into<Size<u32>>, count: usize) -> Result<Self, Error> {
        let size: Size<u32> = size.into();
        Self::with_samples(size, size, count)
    }

    /// Retains the original dimensions for layout when packing downsampled tiles.
    ///
    /// # Errors
    /// Rejects empty or oversized inputs and grids exceeding 2048 texels per side.
    pub fn with_samples(
        size: impl Into<Size<u32>>,
        tile: impl Into<Size<u32>>,
        count: usize,
    ) -> Result<Self, Error> {
        let size: Size<u32> = size.into();
        let tile: Size<u32> = tile.into();
        if !(1..=LIMIT).contains(&count) {
            return Err(Error::Count(count));
        }
        if !(1..=SIDE * SIDE).contains(&size.width.saturating_mul(size.height)) {
            return Err(Error::Dimensions(size));
        }
        if !(1..=SIDE).contains(&tile.width) || !(1..=SIDE).contains(&tile.height) {
            return Err(Error::Dimensions(tile));
        }
        let max_columns = (count as u32).min(SIDE / tile.width);
        let (columns, rows) = (1..=max_columns)
            .rev()
            .map(|cols| (cols, (count as u32).div_ceil(cols)))
            .filter(|&(_, rows)| rows <= SIDE / tile.height)
            .min_by_key(|&(cols, rows)| cols * rows)
            .ok_or(Error::Capacity { count, tile })?;
        let extent = Size::new(columns * tile.width, rows * tile.height);
        Ok(Self {
            size,
            tile,
            extent,
            count,
            deadlines: Vec::with_capacity(count),
            pixels: if count == 1 {
                Vec::new()
            } else {
                vec![0; (extent.width * extent.height * 4) as usize]
            },
        })
    }

    /// Appends a tightly packed straight sRGB RGBA8 frame. Minimum delay is 10 ms.
    ///
    /// # Errors
    /// Rejects extra frames, wrong byte counts and loops over 30 seconds.
    pub fn push(&mut self, pixels: impl Into<Vec<u8>>, delay: Duration) -> Result<(), Error> {
        let index = self.deadlines.len();
        if index == self.count {
            return Err(Error::Incomplete {
                expected: self.count,
                actual: index + 1,
            });
        }
        let pixels: Vec<u8> = pixels.into();
        let expected = (self.tile.width * self.tile.height * 4) as usize;
        if pixels.len() != expected {
            return Err(Error::Length {
                expected,
                actual: pixels.len(),
            });
        }
        let end = self
            .deadlines
            .last()
            .copied()
            .unwrap_or_default()
            .saturating_add(delay.max(MIN_DELAY));
        if end > MAX_DURATION {
            return Err(Error::Duration);
        }
        self.deadlines.push(end);
        if self.count == 1 {
            self.pixels = pixels;
            return Ok(());
        }
        let [left, top] = self.origin(index);
        let start = ((top * self.extent.width + left) * 4) as usize;
        let stride = (self.extent.width * 4) as usize;
        let width = (self.tile.width * 4) as usize;
        let rows = self.pixels[start..]
            .chunks_mut(stride)
            .zip(pixels.chunks_exact(width));
        for (row, input) in rows {
            row[..width].copy_from_slice(input);
        }
        Ok(())
    }

    /// Premultiplies color once for alpha-weighted interpolation.
    ///
    /// # Errors
    /// Rejects an incomplete sequence.
    pub fn finish(mut self, repeat: Repeat) -> Result<Source, Error> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        if self.count != self.deadlines.len() {
            return Err(Error::Incomplete {
                expected: self.count,
                actual: self.deadlines.len(),
            });
        }
        for pixel in self.pixels.chunks_exact_mut(4) {
            let alpha = u16::from(pixel[3]);
            for channel in &mut pixel[..3] {
                *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
            }
        }
        #[cfg(debug_assertions)]
        super::BAKES.fetch_add(1, Ordering::Relaxed);
        Ok(Source {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            frames: Arc::new(self),
            repeat,
        })
    }

    fn origin(&self, index: usize) -> [u32; 2] {
        let columns = self.extent.width / self.tile.width;
        let index = index as u32;
        [
            index % columns * self.tile.width,
            index / columns * self.tile.height,
        ]
    }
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
        let mut frames = Frames::new(size, 1)?;
        frames.push(pixels, MIN_DELAY)?;
        frames.finish(Repeat::Finite(0))
    }

    pub(super) fn id(&self) -> u64 {
        self.id
    }

    pub(super) fn size(&self) -> Size<u32> {
        self.frames.size
    }

    /// Texture dimensions including any empty slots in the last row.
    pub fn extent(&self) -> Size<u32> {
        self.frames.extent
    }

    pub(super) fn pixels(&self) -> &[u8] {
        &self.frames.pixels
    }

    pub(super) fn tile(&self, index: usize) -> [f32; 4] {
        let [x, y] = self.frames.origin(index);
        [x, y, self.frames.tile.width, self.frames.tile.height].map(|v| v as f32)
    }

    pub(super) fn animated(&self) -> bool {
        self.frames.count > 1
    }

    pub(super) fn frame(&self, elapsed: Duration) -> (usize, Option<Duration>) {
        let last = self.frames.count - 1;
        let deadlines = &self.frames.deadlines;
        let period = deadlines[last].as_nanos();
        let passes = elapsed.as_nanos() / period;
        if !self.animated() || matches!(self.repeat, Repeat::Finite(n) if passes > u128::from(n)) {
            return (last, None);
        }
        let phase = Duration::from_nanos((elapsed.as_nanos() % period) as u64);
        let index = deadlines.partition_point(|&end| end <= phase);
        if index == last && matches!(self.repeat, Repeat::Finite(n) if passes == u128::from(n)) {
            return (last, None);
        }
        (index, Some(deadlines[index] - phase))
    }

    /// Clamp-to-edge linear sampling on frame zero, returning straight color.
    pub(super) fn sample(&self, u: f32, v: f32) -> Option<[f32; 4]> {
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return None;
        }
        let axis = |position: f32, length: u32| {
            let p = (position * length as f32 - 0.5).clamp(0.0, (length - 1) as f32);
            let start = p as u32;
            (start, (start + 1).min(length - 1), p.fract())
        };
        let (left, right, dx) = axis(u, self.frames.tile.width);
        let (top, bottom, dy) = axis(v, self.frames.tile.height);
        let read = |x, y, channel| {
            let offset = (y * self.frames.extent.width + x) * 4u32;
            f32::from(self.frames.pixels[offset as usize + channel])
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

    #[test]
    fn cumulative_delays_skip_missed_frames_and_stop_on_the_last_tile() {
        let ms = Duration::from_millis;
        let clip = |repeat| {
            let mut frames = Frames::new([1, 1], 3).unwrap();
            for delay in [0, 20, 50] {
                frames.push([255; 4], ms(delay)).unwrap();
            }
            frames.finish(repeat).unwrap()
        };
        let once = clip(Repeat::Finite(0));
        assert_eq!(once.frame(ms(0)), (0, Some(ms(10))));
        assert_eq!(once.frame(ms(9)), (0, Some(ms(1))));
        assert_eq!(once.frame(ms(10)), (1, Some(ms(20))));
        assert_eq!(once.frame(ms(30)), (2, None));
        assert_eq!(once.frame(ms(80)), (2, None));
        let twice = clip(Repeat::Finite(1));
        assert_eq!(twice.frame(ms(79)), (2, Some(ms(1))));
        assert_eq!(twice.frame(ms(80)), (0, Some(ms(10))));
        assert_eq!(twice.frame(ms(110)), (2, None));
        assert_eq!(twice.frame(Duration::MAX), (2, None));
        assert_eq!(clip(Repeat::Infinite).frame(ms(8017)), (1, Some(ms(13))));
        let still = Source::from_rgba([1, 1], [255; 4]).unwrap();
        assert_eq!(still.frame(ms(0)), (0, None));
    }

    #[test]
    fn packed_tiles_preserve_original_geometry_and_clamp_software_to_frame_zero() {
        let mut frames = Frames::with_samples([1001, 3], [800, 2], 4).unwrap();
        for color in [[255, 0, 0, 255], [0, 0, 255, 255], [0, 255, 0, 255], [0; 4]] {
            frames.push(color.repeat(1600), MIN_DELAY).unwrap();
        }
        let source = frames.finish(Repeat::Infinite).unwrap();
        assert_eq!(source.size(), Size::new(1001, 3));
        assert_eq!(source.extent(), Size::new(1600, 4));
        assert_eq!(source.tile(1), [800.0, 0.0, 800.0, 2.0]);
        assert_eq!(source.tile(2), [0.0, 2.0, 800.0, 2.0]);
        assert_eq!(source.sample(1.0, 1.0), Some([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(&source.pixels()[3200..3204], &[0, 0, 255, 255]);
        assert_eq!(&source.pixels()[12800..12804], &[0, 255, 0, 255]);
    }

    #[test]
    fn bounds_apply_before_allocating_or_appending_a_frame() {
        for count in [0, 121, usize::MAX] {
            assert!(matches!(Frames::new([1, 1], count), Err(Error::Count(_))));
        }
        let frames = Frames::new([270, 95], 60).unwrap();
        assert_eq!(frames.extent, Size::new(1620, 950));
        assert!(matches!(
            Frames::new([540, 190], 60),
            Err(Error::Capacity { .. })
        ));
        let mut frames = Frames::new([1, 1], 2).unwrap();
        assert_eq!(frames.push([0; 4], Duration::MAX), Err(Error::Duration));
        frames.push([0; 4], MAX_DURATION).unwrap();
        assert_eq!(frames.push([0; 4], Duration::ZERO), Err(Error::Duration));
        assert!(matches!(
            frames.finish(Repeat::Infinite),
            Err(Error::Incomplete { .. })
        ));
    }
}
