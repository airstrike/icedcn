//! Glyph sequences ordered from dark to light.

use std::borrow::Cow;

/// Printable ASCII, block shades and Braille patterns. Repeat characters for wider bands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ramp<'a>(Cow<'a, str>);

/// A nonempty, bounded sequence of atlas indices or literal Braille patterns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prepared {
    indices: Vec<u32>,
    symbols: u128,
}

/// The first problem with an edited sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// No brightness bands.
    #[error("Enter at least one character")]
    Empty,
    /// More than [`LIMIT`] bands, counting repeated characters.
    #[error("Use at most {LIMIT} characters")]
    Length,
    /// The first character outside the supported sets.
    #[error("Unsupported character {0:?}")]
    Unsupported(char),
}

/// Maximum number of brightness bands per ramp.
pub const LIMIT: usize = 128;

impl<'a> From<&'a str> for Ramp<'a> {
    fn from(text: &'a str) -> Self {
        Self(Cow::Borrowed(text))
    }
}

impl<'a> From<&'a String> for Ramp<'a> {
    fn from(text: &'a String) -> Self {
        Self::from(text.as_str())
    }
}

impl From<String> for Ramp<'_> {
    fn from(text: String) -> Self {
        Self(Cow::Owned(text))
    }
}

impl Ramp<'_> {
    /// The default ten bands, from a space through punctuation to `@`.
    pub const CLASSIC: Self = Self(Cow::Borrowed(" .:-=+*%#@"));
    /// Five bands of light punctuation for subdued backgrounds.
    pub const MINIMAL: Self = Self(Cow::Borrowed(" .:-+"));
    /// Dots across two bands, then a plus and an asterisk.
    pub const STARS: Self = Self(Cow::Borrowed(" ..+*"));
    /// A space followed by `░▒▓█`.
    pub const BLOCKS: Self = Self(Cow::Borrowed(" ░▒▓█"));
    /// A space, then `1` and `0` in order of increasing ink.
    pub const BINARY: Self = Self(Cow::Borrowed(" 10"));

    /// The sequence as entered, including any leading spaces.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Resolves one glyph per band. Braille patterns need no font or atlas tile.
    ///
    /// # Errors
    /// Rejects unsupported characters and lengths outside 1–128.
    pub fn prepare(&self) -> Result<Prepared, Error> {
        let mut indices = Vec::with_capacity(self.0.len().min(LIMIT));
        let mut symbols = 0;
        for ch in self.0.chars() {
            if indices.len() == LIMIT {
                return Err(Error::Length);
            }
            let tile = match ch {
                ' '..='~' => ch as u32 - 32,
                '░'..='▓' => 95 + ch as u32 - '░' as u32,
                '█' => 98,
                '\u{2800}'..='\u{28ff}' => {
                    indices.push(ch as u32);
                    continue;
                }
                other => return Err(Error::Unsupported(other)),
            };
            indices.push(tile);
            symbols |= 1 << tile;
        }
        if indices.is_empty() {
            return Err(Error::Empty);
        }
        Ok(Prepared { indices, symbols })
    }
}

impl Prepared {
    /// Glyphs in order of increasing brightness. Values 0–98 index [`MASKS`].
    /// Values 0x2800–0x28FF are Unicode Braille characters with the dot mask in the low byte.
    pub fn tiles(&self) -> &[u32] {
        &self.indices
    }

    /// One bit per tile, independent of band order and weight.
    pub(super) fn symbols(&self) -> u128 {
        self.symbols
    }

    /// The entry in [`Self::tiles`] for a brightness clamped to 0–1.
    pub fn tile(&self, luma: f32) -> u32 {
        let n = self.indices.len();
        self.indices[((luma.clamp(0.0, 1.0) * n as f32) as usize).min(n - 1)]
    }
}

// The high bit in each 5-bit row is the left edge. Split at 32 bits so
// the final three pixels fit without special treatment at raster time.
const fn mask(rows: [u8; 7]) -> [u32; 2] {
    let mut bits = 0u64;
    let mut row = 0;
    while row < rows.len() {
        bits = (bits << 5) | rows[row] as u64;
        row += 1;
    }
    [bits as u32, (bits >> 32) as u32]
}

/// Packed 5×7 bitmaps in printable ASCII order, followed by `░▒▓█`.
#[rustfmt::skip]
pub const MASKS: [[u32; 2]; 99] = [
    mask([ 0, 0, 0, 0, 0, 0, 0]), // space
    mask([ 4, 4, 4, 4, 4, 0, 4]), // !
    mask([10,10,10, 0, 0, 0, 0]), // "
    mask([10,10,31,10,31,10,10]), // #
    mask([ 4,15,20,14, 5,30, 4]), // $
    mask([24,25, 2, 4, 8,19, 3]), // %
    mask([12,18,20, 8,21,18,13]), // &
    mask([ 4, 4, 8, 0, 0, 0, 0]), // '
    mask([ 2, 4, 8, 8, 8, 4, 2]), // (
    mask([ 8, 4, 2, 2, 2, 4, 8]), // )
    mask([ 0, 4,21,14,21, 4, 0]), // *
    mask([ 0, 4, 4,31, 4, 4, 0]), // +
    mask([ 0, 0, 0, 0, 0, 4, 8]), // ,
    mask([ 0, 0, 0,14, 0, 0, 0]), // -
    mask([ 0, 0, 0, 0, 0, 4, 0]), // .
    mask([ 0, 1, 2, 4, 8,16, 0]), // /
    mask([14,17,19,21,25,17,14]), // 0
    mask([ 4,12, 4, 4, 4, 4,14]), // 1
    mask([14,17, 1, 2, 4, 8,31]), // 2
    mask([30, 1, 1,14, 1, 1,30]), // 3
    mask([ 2, 6,10,18,31, 2, 2]), // 4
    mask([31,16,16,30, 1, 1,30]), // 5
    mask([ 6, 8,16,30,17,17,14]), // 6
    mask([31, 1, 2, 4, 8, 8, 8]), // 7
    mask([14,17,17,14,17,17,14]), // 8
    mask([14,17,17,15, 1, 2,12]), // 9
    mask([ 0, 0, 4, 0, 0, 4, 0]), // :
    mask([ 0, 0, 4, 0, 0, 4, 8]), // ;
    mask([ 1, 2, 4, 8, 4, 2, 1]), // <
    mask([ 0, 0,14, 0,14, 0, 0]), // =
    mask([16, 8, 4, 2, 4, 8,16]), // >
    mask([14,17, 1, 2, 4, 0, 4]), // ?
    mask([14,17,23,21,23,16,15]), // @
    mask([14,17,17,31,17,17,17]), // A
    mask([30,17,17,30,17,17,30]), // B
    mask([14,17,16,16,16,17,14]), // C
    mask([30,17,17,17,17,17,30]), // D
    mask([31,16,16,30,16,16,31]), // E
    mask([31,16,16,30,16,16,16]), // F
    mask([14,17,16,23,17,17,15]), // G
    mask([17,17,17,31,17,17,17]), // H
    mask([14, 4, 4, 4, 4, 4,14]), // I
    mask([ 7, 2, 2, 2, 2,18,12]), // J
    mask([17,18,20,24,20,18,17]), // K
    mask([16,16,16,16,16,16,31]), // L
    mask([17,27,21,21,17,17,17]), // M
    mask([17,17,25,21,19,17,17]), // N
    mask([14,17,17,17,17,17,14]), // O
    mask([30,17,17,30,16,16,16]), // P
    mask([14,17,17,17,21,18,13]), // Q
    mask([30,17,17,30,20,18,17]), // R
    mask([15,16,16,14, 1, 1,30]), // S
    mask([31, 4, 4, 4, 4, 4, 4]), // T
    mask([17,17,17,17,17,17,14]), // U
    mask([17,17,17,17,17,10, 4]), // V
    mask([17,17,17,21,21,21,10]), // W
    mask([17,17,10, 4,10,17,17]), // X
    mask([17,17,10, 4, 4, 4, 4]), // Y
    mask([31, 1, 2, 4, 8,16,31]), // Z
    mask([14, 8, 8, 8, 8, 8,14]), // [
    mask([ 0,16, 8, 4, 2, 1, 0]), // \
    mask([14, 2, 2, 2, 2, 2,14]), // ]
    mask([ 4,10,17, 0, 0, 0, 0]), // ^
    mask([ 0, 0, 0, 0, 0, 0,31]), // _
    mask([ 8, 4, 2, 0, 0, 0, 0]), // grave
    mask([ 0, 0,14, 1,15,17,15]), // a
    mask([16,16,22,25,17,17,30]), // b
    mask([ 0, 0,15,16,16,16,15]), // c
    mask([ 1, 1,13,19,17,17,15]), // d
    mask([ 0, 0,14,17,31,16,15]), // e
    mask([ 6, 9, 8,28, 8, 8, 8]), // f
    mask([ 0,15,17,17,15, 1,14]), // g
    mask([16,16,22,25,17,17,17]), // h
    mask([ 4, 0,12, 4, 4, 4,14]), // i
    mask([ 2, 0, 6, 2, 2,18,12]), // j
    mask([16,16,18,20,24,20,18]), // k
    mask([12, 4, 4, 4, 4, 4,14]), // l
    mask([ 0, 0,26,21,21,17,17]), // m
    mask([ 0, 0,22,25,17,17,17]), // n
    mask([ 0, 0,14,17,17,17,14]), // o
    mask([ 0,30,17,17,30,16,16]), // p
    mask([ 0,15,17,17,15, 1, 1]), // q
    mask([ 0, 0,22,25,16,16,16]), // r
    mask([ 0, 0,15,16,14, 1,30]), // s
    mask([ 8, 8,28, 8, 8, 9, 6]), // t
    mask([ 0, 0,17,17,17,19,13]), // u
    mask([ 0, 0,17,17,17,10, 4]), // v
    mask([ 0, 0,17,17,21,21,10]), // w
    mask([ 0, 0,17,10, 4,10,17]), // x
    mask([ 0,17,17,17,15, 1,14]), // y
    mask([ 0, 0,31, 2, 4, 8,31]), // z
    mask([ 3, 4, 4, 8, 4, 4, 3]), // {
    mask([ 4, 4, 4, 4, 4, 4, 4]), // |
    mask([24, 4, 4, 2, 4, 4,24]), // }
    mask([ 0, 0, 9,21,18, 0, 0]), // ~
    mask([17, 0,10, 0,17, 0,10]), // ░
    mask([21,10,21,10,21,10,21]), // ▒
    mask([21,31,14,31,21,31,14]), // ▓
    mask([31,31,31,31,31,31,31]), // █
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_add_ink_monotonically() {
        for ramp in [
            Ramp::CLASSIC,
            Ramp::MINIMAL,
            Ramp::STARS,
            Ramp::BLOCKS,
            Ramp::BINARY,
        ] {
            let prepared = ramp.prepare().unwrap();
            let coverage: Vec<u32> = prepared
                .tiles()
                .iter()
                .map(|&tile| {
                    let [low, high] = MASKS[tile as usize];
                    low.count_ones() + high.count_ones()
                })
                .collect();
            assert_eq!(coverage[0], 0);
            assert!(coverage.is_sorted(), "{ramp:?} {coverage:?}");
            assert!(coverage.last().unwrap() > &0);
        }
    }

    #[test]
    fn bands_include_repetitions_and_the_brightest_interval() {
        let ramp = Ramp::from("  █.").prepare().unwrap();
        assert_eq!(ramp.tiles(), &[0, 0, 98, 14]);
        for (brightness, tile) in [
            (-1.0, 0),
            (0.25, 0),
            (0.49999, 0),
            (0.5, 98),
            (0.74999, 98),
            (0.75, 14),
            (1.0, 14),
            (1.1, 14),
        ] {
            assert_eq!(ramp.tile(brightness), tile);
        }
        let single = Ramp::from("*").prepare().unwrap();
        assert_eq!(single.tile(0.0), single.tile(1.0));
        assert_eq!(
            Ramp::BLOCKS.prepare().unwrap().tiles(),
            &[0, 95, 96, 97, 98]
        );
    }

    #[test]
    fn braille_patterns_preserve_weights_without_using_atlas_space() {
        for pattern in '\u{2800}'..='\u{28ff}' {
            let ramp = Ramp::from(format!(" {pattern}{pattern}█"))
                .prepare()
                .unwrap();
            assert_eq!(ramp.tiles(), &[0, pattern as u32, pattern as u32, 98]);
            assert_eq!(ramp.symbols(), 1 | 1 << 98);
        }
        assert_eq!(
            Ramp::from("⣿".repeat(LIMIT)).prepare().unwrap().symbols(),
            0
        );
        assert_eq!(
            Ramp::from("⣿".repeat(LIMIT + 1)).prepare(),
            Err(Error::Length)
        );
    }

    #[test]
    fn limits_count_characters_and_reject_unsupported_input() {
        assert_eq!(Ramp::from("").prepare(), Err(Error::Empty));
        assert_eq!(
            Ramp::from("█".repeat(128)).prepare().unwrap().tiles().len(),
            128
        );
        assert_eq!(Ramp::from("*".repeat(129)).prepare(), Err(Error::Length));
        for ch in ['\n', '\u{7f}', '♥', '\u{27ff}', '\u{2900}'] {
            assert_eq!(
                Ramp::from(ch.to_string()).prepare(),
                Err(Error::Unsupported(ch))
            );
        }
    }
}
