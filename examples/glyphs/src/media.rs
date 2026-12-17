//! GIF metadata and composited frames for the glyph demonstration.

use std::io::Cursor;
use std::num::NonZeroU64;
#[cfg(debug_assertions)]
use std::sync::atomic::{AtomicUsize, Ordering};

use iced_core::time::Duration;
use icedcn::widget::glyphs::{Source, source};
use image::codecs::gif::GifDecoder;
use image::{AnimationDecoder, ImageDecoder, imageops};
use resvg::usvg;

#[cfg(debug_assertions)]
static DECODES: AtomicUsize = AtomicUsize::new(0);

struct Clip<'a> {
    repeat: source::Repeat,
    tile: (u32, u32),
    images: image::Frames<'a>,
    frames: source::Frames,
}

/// Number of image decodes, including SVG parses. One decode per GIF.
#[cfg(debug_assertions)]
pub fn decodes() -> usize {
    DECODES.load(Ordering::Relaxed) + crate::art::decodes()
}

/// An unreadable or oversized animation.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Gif(#[from] gif::DecodingError),
    #[error(transparent)]
    Image(#[from] image::ImageError),
    #[error(transparent)]
    Svg(#[from] usvg::Error),
    #[error(transparent)]
    Source(#[from] source::Error),
}

/// Tomruen, public domain. <https://commons.wikimedia.org/wiki/File:Lunar_libration_with_phase2.gif>
pub fn moon() -> Result<Source, Error> {
    Clip::new(include_bytes!("../assets/moon.gif"))?.bake()
}

impl<'a> Clip<'a> {
    fn new(bytes: &'a [u8]) -> Result<Self, Error> {
        // A missing loop extension and infinite repetition are indistinguishable in image.
        let mut options = gif::DecodeOptions::new();
        // Bound ICC and XMP separately before reopening the same bytes for compositing.
        let metadata = NonZeroU64::new(2 * 1024 * 1024).expect("the metadata budget is positive");
        options.set_memory_limit(gif::MemoryLimit::Bytes(metadata));
        options.skip_frame_decoding(true);
        options.check_frame_consistency(true);
        let mut info = options.read_info(bytes)?;
        let repeat = match info.repeat() {
            gif::Repeat::Finite(n) => source::Repeat::Finite(n),
            gif::Repeat::Infinite => source::Repeat::Infinite,
        };
        let width = u32::from(info.width());
        let height = u32::from(info.height());
        let mut count = 0;
        while info.next_frame_info()?.is_some() {
            count += 1;
            if count > source::LIMIT {
                return Err(source::Error::Count(count).into());
            }
        }
        drop(info);

        let longest = width.max(height).max(192);
        let resize = |side: u32| ((side * 192 + longest / 2) / longest).max(1);
        let tile = (resize(width), resize(height));
        let frames = source::Frames::with_samples((width, height), tile, count)?;

        // Three 4 MP disposal buffers plus 16 MiB for metadata, codec scratch and scaling.
        let mut decoder = GifDecoder::new(Cursor::new(bytes))?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(48 * 1024 * 1024);
        decoder.set_limits(limits)?;
        Ok(Self {
            repeat,
            tile,
            images: decoder.into_frames(),
            frames,
        })
    }

    fn bake(mut self) -> Result<Source, Error> {
        #[cfg(debug_assertions)]
        DECODES.fetch_add(1, Ordering::Relaxed);
        for frame in self.images {
            let frame = frame?;
            let delay: Duration = frame.delay().into();
            let image = frame.into_buffer();
            let pixels = if self.tile == image.dimensions() {
                image
            } else {
                // Composited GIF pixels are opaque or transparent black. Restore straight
                // color at partially covered edges after averaging premultiplied samples.
                let mut scaled = imageops::thumbnail(&image, self.tile.0, self.tile.1);
                for pixel in scaled.pixels_mut() {
                    let alpha = u16::from(pixel[3]);
                    if (1..255).contains(&alpha) {
                        for channel in &mut pixel.0[..3] {
                            *channel = ((u16::from(*channel) * 255 + alpha / 2) / alpha) as u8;
                        }
                    }
                }
                scaled
            };
            self.frames.push(pixels.into_raw(), delay)?;
        }
        Ok(self.frames.finish(self.repeat)?)
    }
}

#[cfg(test)]
mod tests {
    use gif::DisposalMethod;

    use super::*;

    fn fixture(repeat: gif::Repeat) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut writer =
            gif::Encoder::new(&mut bytes, 2, 1, &[0, 0, 0, 255, 0, 0, 0, 255, 0]).unwrap();
        writer.set_repeat(repeat).unwrap();
        for (indices, dispose) in [
            ([1, 1], DisposalMethod::Keep),
            ([0, 2], DisposalMethod::Previous),
            ([2, 0], DisposalMethod::Background),
            ([0, 1], DisposalMethod::Keep),
        ] {
            writer
                .write_frame(&gif::Frame {
                    width: 2,
                    height: 1,
                    delay: 1,
                    transparent: Some(0),
                    dispose,
                    buffer: indices.to_vec().into(),
                    ..gif::Frame::default()
                })
                .unwrap();
        }
        drop(writer);
        bytes
    }

    #[test]
    fn transparent_pixels_follow_previous_and_background_disposal() {
        let bytes = fixture(gif::Repeat::Finite(0));
        let clip = Clip::new(&bytes).unwrap();
        assert_eq!(clip.repeat, source::Repeat::Finite(0));
        let red = [255, 0, 0, 255];
        let green = [0, 255, 0, 255];
        let expected = [[red, red], [red, green], [green, red], [[0; 4], red]];
        let mut images = clip.images;
        for pixels in expected {
            assert_eq!(
                images.next().unwrap().unwrap().buffer().as_raw(),
                &pixels.concat()
            );
        }
        assert!(images.next().is_none());
        assert_eq!(
            Clip::new(&fixture(gif::Repeat::Finite(3))).unwrap().repeat,
            source::Repeat::Finite(3)
        );
        assert_eq!(
            Clip::new(&fixture(gif::Repeat::Infinite)).unwrap().repeat,
            source::Repeat::Infinite
        );
    }

    #[test]
    fn malformed_and_oversized_gifs_fail_before_baking() {
        let mut bytes = fixture(gif::Repeat::Infinite);
        assert!(Clip::new(&bytes[..20]).is_err());
        bytes[6..10].fill(255);
        assert!(matches!(
            Clip::new(&bytes),
            Err(Error::Source(source::Error::Dimensions(_)))
        ));
    }

    #[test]
    fn switching_images_reuses_the_moon_texture_on_the_cpu() {
        use crate::{Image, Message, State};

        let clip = Clip::new(include_bytes!("../assets/moon.gif")).unwrap();
        assert_eq!(clip.repeat, source::Repeat::Infinite);
        assert_eq!(clip.tile, (192, 180));
        drop(clip);

        let mut state = State::new();
        state.update(Message::Image(Image::Moon));
        assert_eq!(state.images[&Image::Moon].extent(), [1920, 900].into());
        #[cfg(debug_assertions)]
        let decoded = DECODES.load(Ordering::Relaxed);
        state.update(Message::Playback(true));
        for image in [Image::Horizon, Image::Moon, Image::Logo, Image::Moon] {
            state.update(Message::Image(image));
            let _ = state.view();
        }
        assert_eq!(state.images[&Image::Logo].extent(), [1920, 720].into());
        #[cfg(debug_assertions)]
        assert_eq!(DECODES.load(Ordering::Relaxed), decoded);
    }
}
