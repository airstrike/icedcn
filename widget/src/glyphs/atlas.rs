//! Single-channel coverage shared by the fragment shader and software still.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Weak};

use iced_core::{Em, Font, Point, Size};
use iced_renderer::graphics::text::{self, cosmic_text};

#[cfg(debug_assertions)]
use super::Ordering;
use super::ramp;

const TILE: Size<u32> = Size::new(5, 7);
const COLUMNS: u32 = 11;
const ROWS: u32 = ramp::MASKS.len() as u32 / COLUMNS;

#[derive(Debug)]
pub struct Atlas {
    key: Option<Key>,
    pixels: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    font: Font,
    version: text::Version,
    tile: Size<u32>,
    symbols: u128,
}

pub static BITMAP: LazyLock<Arc<Atlas>> = LazyLock::new(|| {
    let mut atlas = Atlas::empty(None);
    for (tile, words) in ramp::MASKS.iter().enumerate() {
        for y in 0..TILE.height {
            for x in 0..TILE.width {
                let bit = 34 - y * TILE.width - x;
                let word = words[(bit / 32) as usize];
                let index = atlas.index(tile as u32, x, y);
                atlas.pixels[index] = ((word >> (bit % 32)) & 1) as u8 * 255;
            }
        }
    }
    Arc::new(atlas)
});

impl Atlas {
    fn empty(key: Option<Key>) -> Self {
        let tile = key.map_or(TILE, |key| key.tile);
        let len = tile.width * tile.height * COLUMNS * ROWS;
        Self {
            key,
            pixels: vec![0; len as usize],
        }
    }

    pub fn prepare(font: Option<Font>, cell: Size<u32>, ramp: &ramp::Prepared) -> Arc<Self> {
        // Spaces and literal Braille do not require any font glyphs.
        let Some(font) = font.filter(|_| ramp.symbols() & !1 != 0) else {
            return Arc::clone(&BITMAP);
        };
        let mut system = text::font_system().write().expect("iced font system");
        let key = Key {
            font,
            version: system.version(),
            // At most 8× the design pitch, or 528×720 texels for all 99 tiles.
            tile: Size::new(cell.width.min(48), cell.height.min(80)),
            symbols: ramp.symbols(),
        };
        key.resolve(system.raw())
    }

    pub fn key(&self) -> Option<Key> {
        self.key
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    fn tile(&self) -> Size<u32> {
        self.key.map_or(TILE, |key| key.tile)
    }

    pub fn size(&self) -> Size<u32> {
        Size::new(self.tile().width * COLUMNS, self.tile().height * ROWS)
    }

    fn index(&self, tile: u32, x: u32, y: u32) -> usize {
        let column = tile % COLUMNS * self.tile().width + x;
        let row = tile / COLUMNS * self.tile().height + y;
        (row * self.size().width + column) as usize
    }

    pub fn sample(&self, tile: u32, point: Point<u32>, size: Size<u32>) -> u8 {
        let texel = |position, length, extent| (2 * position + 1) * extent / (2 * length);
        self.coverage(
            tile,
            texel(point.x, size.width, self.tile().width),
            texel(point.y, size.height, self.tile().height),
        )
    }

    fn coverage(&self, tile: u32, x: u32, y: u32) -> u8 {
        self.pixels[self.index(tile, x, y)]
    }

    pub fn placement(&self, cell: Size<u32>) -> (Size<u32>, Size<u32>) {
        if self.key.is_some() {
            return (Size::default(), cell);
        }
        let scale = (cell.width / TILE.width)
            .min(cell.height / TILE.height)
            .max(1);
        let size = Size::new(
            (TILE.width * scale).min(cell.width),
            (TILE.height * scale).min(cell.height),
        );
        ((cell - size) / 2, size)
    }

    fn bitmap(&mut self, tile: u32) {
        let (offset, size) = BITMAP.placement(self.tile());
        for y in 0..size.height {
            for x in 0..size.width {
                let i = self.index(tile, offset.width + x, offset.height + y);
                self.pixels[i] = BITMAP.sample(tile, Point::new(x, y), size);
            }
        }
    }
}

impl Key {
    fn resolve(self, fonts: &mut cosmic_text::FontSystem) -> Arc<Atlas> {
        // Keep only weak references across widget instances.
        thread_local! {
            static CACHE: RefCell<HashMap<Key, Weak<Atlas>>> = RefCell::default();
        }
        CACHE.with_borrow_mut(|cache| {
            if let Some(atlas) = cache.get(&self).and_then(Weak::upgrade) {
                return atlas;
            }
            cache.retain(|_, atlas| atlas.strong_count() > 0);
            let atlas = Arc::new(self.rasterize(fonts));
            cache.insert(self, Arc::downgrade(&atlas));
            atlas
        })
    }

    fn rasterize(self, fonts: &mut cosmic_text::FontSystem) -> Atlas {
        let mut atlas = Atlas::empty(Some(self));
        let width = self.tile.width as f32;
        let height = self.tile.height as f32;
        let attrs = text::to_attributes(self.font, Em(0.0), &[], &[]);
        let mut buffer = cosmic_text::Buffer::new_empty(cosmic_text::Metrics::new(height, height));
        let mut glyphs = Vec::new();
        let mut ascent = 0.0_f32;
        let mut descent = 0.0_f32;
        let mut advance = 0.0_f32;
        let symbols = (' '..='~').chain("░▒▓█".chars()).enumerate();
        for (tile, ch) in symbols {
            if ch == ' ' || self.symbols & (1 << tile) == 0 {
                continue;
            }
            let tile = tile as u32;
            // Advanced shaping would panic with an empty font database.
            if fonts.db().is_empty() {
                atlas.bitmap(tile);
                continue;
            }
            buffer.set_text(
                ch.encode_utf8(&mut [0; 4]),
                &attrs,
                cosmic_text::Shaping::Advanced,
                None,
            );
            buffer.shape_until_scroll(fonts, false);
            let Some(run) = buffer.layout_runs().next() else {
                atlas.bitmap(tile);
                continue;
            };
            let Some(glyph) = run.glyphs.first().filter(|glyph| glyph.glyph_id != 0) else {
                atlas.bitmap(tile);
                continue;
            };
            ascent = ascent.max(run.max_ascent);
            descent = descent.max(run.max_descent);
            advance = advance.max(glyph.w);
            glyphs.push((tile, glyph.clone()));
        }

        if glyphs.is_empty() {
            return atlas;
        }
        let scale = (height / (ascent + descent)).min(width / advance).min(1.0);
        let baseline = ((height + (ascent - descent) * scale) * 0.5).round();
        let mut cache = cosmic_text::SwashCache::new();
        for (tile, glyph) in glyphs {
            let left = (width - glyph.w * scale) * 0.5;
            let physical = glyph.physical((left, baseline), scale);
            let mut visible = false;
            #[cfg(debug_assertions)]
            super::RASTERIZATIONS.fetch_add(1, Ordering::Relaxed);
            cache.with_pixels(
                fonts,
                physical.cache_key,
                cosmic_text::Color::rgb(255, 255, 255),
                |x, y, color| {
                    let x = (physical.x + x) as u32;
                    let y = (physical.y + y) as u32;
                    if x < self.tile.width && y < self.tile.height && color.a() > 0 {
                        let index = atlas.index(tile, x, y);
                        atlas.pixels[index] = color.a();
                        visible = true;
                    }
                },
            );
            if !visible {
                atlas.bitmap(tile);
            }
        }
        atlas
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_registration_replaces_fallback_coverage() {
        use cosmic_text::fontdb;
        use std::borrow::Cow;

        let mut fonts = cosmic_text::FontSystem::new_with_locale_and_db(
            "en-US".into(),
            fontdb::Database::new(),
        );
        let ramp = ramp::Ramp::from(" AA").prepare().unwrap();
        let key = Key {
            font: Font::new("Geist Mono"),
            version: text::Version::default(),
            tile: Size::new(12, 20),
            symbols: ramp.symbols(),
        };
        assert_eq!(key.symbols.count_ones(), 2);
        let fallback = key.resolve(&mut fonts);
        let a = ramp.tile(1.0);
        assert_eq!(fallback.coverage(a, 3, 3), 255);
        assert!(fallback.pixels().iter().all(|&v| v == 0 || v == 255));

        let bytes = crate::glyphs::GEIST_MONO;
        fonts.db_mut().load_font_data(bytes.to_vec());
        let version = {
            let mut system = text::font_system().write().unwrap();
            system.load_font(Cow::Borrowed(bytes));
            system.version()
        };
        let registered = Key { version, ..key }.resolve(&mut fonts);
        assert_ne!(registered.key(), fallback.key());
        assert!(registered.pixels().iter().any(|&v| v > 0 && v < 255));
        for y in 0..key.tile.height {
            for x in 0..key.tile.width {
                assert_eq!(registered.coverage(0, x, y), 0);
                assert_eq!(registered.coverage(a + 1, x, y), 0);
            }
        }
    }

    #[test]
    fn tile_edges_and_word_boundary_are_preserved() {
        let slash = '/' as u32 - 32;
        let z = 'Z' as u32 - 32;
        assert_eq!(BITMAP.coverage(slash, 4, 1), 255);
        assert_eq!(BITMAP.coverage(slash, 0, 5), 255);
        assert_eq!(BITMAP.coverage(slash, 0, 1), 0);
        for x in 0..5 {
            assert_eq!(BITMAP.coverage(z, x, 0), 255);
            assert_eq!(BITMAP.coverage(z, x, 6), 255);
            for y in 0..7 {
                assert_eq!(BITMAP.coverage(0, x, y), 0);
                assert_eq!(BITMAP.coverage(98, x, y), 255);
            }
        }
    }
}
