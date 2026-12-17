//! Bundled stills and poses of the static logo.

use std::f32::consts::TAU;
#[cfg(debug_assertions)]
use std::sync::atomic::{AtomicUsize, Ordering};

use iced_core::time::Duration;
use icedcn::widget::glyphs::{Source, source};
use resvg::{tiny_skia, usvg};

use crate::media;

#[cfg(debug_assertions)]
static DECODES: AtomicUsize = AtomicUsize::new(0);

/// PNG decodes and SVG parses.
#[cfg(debug_assertions)]
pub fn decodes() -> usize {
    DECODES.load(Ordering::Relaxed)
}

/// Webb's Cosmic Cliffs in the Carina Nebula (NASA, ESA, CSA, STScI).
/// <https://science.nasa.gov/asset/webb/cosmic-cliffs-in-the-carina-nebula-nircam-image/>
pub fn carina() -> Source {
    #[cfg(debug_assertions)]
    DECODES.fetch_add(1, Ordering::Relaxed);
    let bytes = include_bytes!("../assets/carina.png");
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .expect("the bundled nebula is a PNG")
        .into_rgba8();
    Source::from_rgba(image.dimensions(), image.into_raw())
        .expect("the bundled nebula fits a 2048² texture")
}

/// Twenty-four static poses over three seconds.
pub fn logo() -> Result<Source, media::Error> {
    const POSES: usize = 24;
    #[cfg(debug_assertions)]
    DECODES.fetch_add(1, Ordering::Relaxed);
    let tree = usvg::Tree::from_data(
        include_bytes!("../../../assets/logo.svg"),
        &usvg::Options::default(),
    )?;
    let mut frames = source::Frames::new([SIDE, SIDE], POSES)?;
    for pose in 0..POSES {
        let angle = 12.0 * (TAU * pose as f32 / POSES as f32).sin();
        frames.push(svg(&tree, angle), Duration::from_millis(125))?;
    }
    Ok(frames.finish(source::Repeat::Infinite)?)
}

const SIDE: u32 = 240;

fn svg(tree: &usvg::Tree, angle: f32) -> Vec<u8> {
    let mut image =
        tiny_skia::Pixmap::new(SIDE, SIDE).expect("fixed logo dimensions fit in memory");
    let scale = SIDE as f32 / tree.size().width();
    let center = SIDE as f32 * 0.5;
    let transform =
        tiny_skia::Transform::from_scale(scale, scale).post_rotate_at(angle, center, center);
    resvg::render(tree, transform, &mut image.as_mut());
    image.take_demultiplied()
}

/// All 256 grayscale levels for the ramp preview.
pub fn gradient() -> Source {
    let pixels: Vec<u8> = (0..=255).flat_map(|x| [x, x, x, 255]).collect();
    Source::from_rgba([256, 1], pixels).expect("the gradient contains 256 opaque samples")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translucent_svg_matches_straight_rgba() {
        let tree = usvg::Tree::from_data(
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1">
            <rect width="1" height="1" fill="red" opacity="0.5"/>
        </svg>"#,
            &usvg::Options::default(),
        )
        .unwrap();
        let shape = svg(&tree, 0.0);
        assert!(shape.chunks_exact(4).all(|pixel| pixel == [255, 0, 0, 128]));
    }
}
