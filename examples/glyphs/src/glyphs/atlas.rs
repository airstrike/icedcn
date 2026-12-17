//! Single-channel coverage shared by the fragment shader and software still.

use std::sync::LazyLock;

use iced_core::Size;

use super::ramp;

pub const TILE: Size<u32> = Size::new(5, 7);
pub const SIZE: Size<u32> = Size::new(TILE.width * ramp::MASKS.len() as u32, TILE.height);

pub static PIXELS: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let mut pixels = Vec::with_capacity((SIZE.width * SIZE.height) as usize);
    for y in 0..TILE.height {
        for words in ramp::MASKS {
            for x in 0..TILE.width {
                let bit = 34 - y * TILE.width - x;
                let word = words[(bit / 32) as usize];
                pixels.push(((word >> (bit % 32)) & 1) as u8 * 255);
            }
        }
    }
    pixels
});

/// Centers the largest integral multiple of a 5×7 tile in the cell.
pub fn placement(cell: Size<u32>) -> (Size<u32>, Size<u32>) {
    let scale = (cell.width / TILE.width)
        .min(cell.height / TILE.height)
        .max(1);
    let size = Size::new(
        (TILE.width * scale).min(cell.width),
        (TILE.height * scale).min(cell.height),
    );
    ((cell - size) / 2, size)
}

pub fn coverage(tile: u32, x: u32, y: u32) -> u8 {
    PIXELS[(y * SIZE.width + tile * TILE.width + x) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_edges_and_word_boundary_are_preserved() {
        let slash = '/' as u32 - 32;
        let z = 'Z' as u32 - 32;
        assert_eq!(coverage(slash, 4, 1), 255);
        assert_eq!(coverage(slash, 0, 5), 255);
        assert_eq!(coverage(slash, 0, 1), 0);
        for x in 0..5 {
            assert_eq!(coverage(z, x, 0), 255);
            assert_eq!(coverage(z, x, 6), 255);
            for y in 0..7 {
                assert_eq!(coverage(0, x, y), 0);
                assert_eq!(coverage(98, x, y), 255);
            }
        }
    }
}
