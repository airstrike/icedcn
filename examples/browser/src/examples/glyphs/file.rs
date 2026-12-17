//! Load a selected or dropped image locally, once per selection.
use std::io::Cursor;

use icedcn::widget::glyphs::Source;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

#[cfg(not(target_arch = "wasm32"))]
pub type File = std::path::PathBuf;
#[cfg(target_arch = "wasm32")]
pub use web_sys::File;

#[derive(Clone, Debug)]
pub struct Image {
    pub name: String,
    pub source: Source,
}

const MAX_BYTES: u64 = 24 * 1024 * 1024;
const LARGE: &str = "Choose an image up to 24 MiB and 32 megapixels.";
const READ: &str = "Couldn’t read this file. Try another image.";
const INVALID: &str = "Choose a valid PNG, JPEG, or WebP image.";

pub async fn open(file: Option<File>) -> Option<Result<Image, &'static str>> {
    let file = match file {
        Some(file) => file,
        None => {
            let handle = rfd::AsyncFileDialog::new()
                .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
                .await?;
            #[cfg(target_arch = "wasm32")]
            let file = handle.inner().clone();
            #[cfg(not(target_arch = "wasm32"))]
            let file = handle.into();
            file
        }
    };
    Some(read(file).await)
}

#[cfg(not(target_arch = "wasm32"))]
async fn read(path: File) -> Result<Image, &'static str> {
    use std::fs;
    use std::io::Read;
    use tokio::task;

    task::spawn_blocking(move || {
        let name = path.file_name().ok_or(READ)?.to_string_lossy().into_owned();
        let file = fs::File::open(path).map_err(|_| READ)?;
        if !file.metadata().map_err(|_| READ)?.is_file() {
            return Err(READ);
        }
        let mut bytes = Vec::new();
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| READ)?;
        decode(name, &bytes)
    })
    .await
    .map_err(|_| READ)?
}

#[cfg(target_arch = "wasm32")]
async fn read(file: File) -> Result<Image, &'static str> {
    use js_sys::Uint8Array;
    use wasm_bindgen_futures::JsFuture;

    if file.size() > MAX_BYTES as f64 {
        return Err(LARGE);
    }
    let bytes = JsFuture::from(file.array_buffer())
        .await
        .map_err(|_| READ)?;
    decode(file.name(), &Uint8Array::new(&bytes).to_vec())
}

fn decode(name: String, bytes: &[u8]) -> Result<Image, &'static str> {
    if bytes.len() as u64 > MAX_BYTES {
        return Err(LARGE);
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| INVALID)?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
    ) {
        return Err(INVALID);
    }
    let mut limits = Limits::default();
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|_| INVALID)?;
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 {
        return Err(INVALID);
    }
    if u64::from(width) * u64::from(height) > 32_000_000
        || decoder.total_bytes() > 128 * 1024 * 1024
    {
        return Err(LARGE);
    }
    let orientation = decoder.orientation().map_err(|_| INVALID)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(|_| INVALID)?;
    if width.max(height) > 1024 {
        image = image.thumbnail(1024, 1024);
    }
    image.apply_orientation(orientation);
    let rgba = image.into_rgba8();
    let source = Source::from_rgba(rgba.dimensions(), rgba.into_raw()).map_err(|_| INVALID)?;
    Ok(Image { name, source })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_by_content_and_rejects_unreadable_files() {
        let pixels = include_bytes!("../../../../glyphs/assets/carina.png");
        let image = decode("Carina".into(), pixels).expect("sample photo");
        assert_eq!(image.name, "Carina");
        assert_eq!(decode("broken.png".into(), b"broken").unwrap_err(), INVALID);
    }
}
