//! Static images for the glyph demonstration.

use resvg::{tiny_skia, usvg};

use crate::glyphs::Source;

pub fn horizon() -> Source {
    let bytes = include_bytes!("../assets/horizon.png");
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .expect("the bundled horizon is a PNG")
        .into_rgba8();
    Source::from_rgba(image.dimensions(), image.into_raw())
        .expect("the bundled horizon fits a 2048² texture")
}

pub fn logo() -> Source {
    let pixels = svg(include_bytes!("../../../assets/logo.svg"));
    Source::from_rgba([450, 450], pixels).expect("one straight RGBA sample per pixmap pixel")
}

fn svg(bytes: &[u8]) -> Vec<u8> {
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default())
        .expect("the bundled logo is a static SVG");
    let mut image = tiny_skia::Pixmap::new(450, 450).expect("fixed logo dimensions fit in memory");
    let scale = 450.0 / tree.size().width();
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut image.as_mut());
    image.take_demultiplied()
}

pub fn gradient() -> Source {
    let pixels: Vec<u8> = (0..=255).flat_map(|x| [x, x, x, 255]).collect();
    Source::from_rgba([256, 1], pixels).expect("the gradient contains 256 opaque samples")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translucent_svg_matches_straight_rgba() {
        let shape = svg(
            br#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1">
            <rect width="1" height="1" fill="red" opacity="0.5"/>
        </svg>"#,
        );
        assert!(shape.chunks_exact(4).all(|pixel| pixel == [255, 0, 0, 128]));
    }
}
