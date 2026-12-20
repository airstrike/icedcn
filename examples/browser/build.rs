#[path = "src/page/heading.rs"]
mod heading;
#[path = "src/component/glyphs/samples.rs"]
mod samples;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-changed=fonts/icons.toml");
    iced_lucide::build("fonts/icons.toml").expect("Build icon module");
    println!("cargo::rerun-if-changed=snippets");
    println!("cargo::rerun-if-changed=src/page/heading.rs");
    let output = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    glyphs(&output)?;
    bundle_snippets(output)?;
    Ok(())
}

// Sample the original artwork above the resolution of the preview grids.
// Only the prepared pixels go into the application.
fn glyphs(output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use image::codecs::gif::GifDecoder;
    use image::{AnimationDecoder, imageops};

    let assets = Path::new("../glyphs/assets");
    println!("cargo::rerun-if-changed=../glyphs/assets/carina.png");
    println!("cargo::rerun-if-changed=../glyphs/assets/moon.gif");
    let carina = image::open(assets.join("carina.png"))?;
    let (width, height) = samples::CARINA;
    let pixels = carina.thumbnail_exact(width, height).into_rgba8();
    fs::write(output.join("carina.rgba"), pixels.as_raw())?;

    // Start at full moon so the disk is visible on the software renderer too.
    let file = io::BufReader::new(fs::File::open(assets.join("moon.gif"))?);
    let (width, height) = samples::MOON;
    let mut moon = Vec::new();
    let mut full = (0, 0);
    for frame in GifDecoder::new(file)?.into_frames() {
        let frame = frame?;
        assert_eq!(frame.delay().numer_denom_ms(), (samples::DELAY_MS, 1));
        let mut gray = imageops::grayscale(frame.buffer());
        // In this GIF the timestamp is white on black in the first 20 rows.
        // Keep the much dimmer lunar limb that reaches those rows.
        for sample in gray.rows_mut().take(20).flatten() {
            if sample[0] == 254 {
                sample[0] = 0;
            }
        }
        let pixels = imageops::thumbnail(&gray, width, height).into_raw();
        let brightness = pixels.iter().map(|&sample| u32::from(sample)).sum::<u32>();
        full = full.max((brightness, moon.len()));
        moon.extend(pixels);
    }
    moon.rotate_left(full.1);
    fs::write(output.join("moon.luma"), moon)?;
    Ok(())
}

fn bundle_snippets(output: PathBuf) -> io::Result<()> {
    let mut files = fs::read_dir("snippets")?
        .map(|entry| entry.map(|file| file.path()))
        .collect::<io::Result<Vec<_>>>()?;
    files.sort();

    let mut bundle = fs::File::create(output.join("snippets.rs"))?;
    let mut headings = fs::File::create(output.join("headings.rs"))?;
    writeln!(
        headings,
        "pub(super) const OUTLINES: &[(&str, Option<(u8, &str)>, &[(u8, &str)])] = &["
    )?;
    writeln!(
        bundle,
        "pub(super) fn snippet(path: &str) -> Option<&'static str> {{ match path {{"
    )?;
    for path in files {
        if path.extension().is_some_and(|ext| ext == "md") {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or(io::ErrorKind::InvalidData)?;
            let file = format!("snippets/{name}");
            let key = format!("examples/browser/{file}");
            let include = format!("/{file}");
            let source = fs::read_to_string(path)?;
            let outline = heading::outline(&source);
            let (title, body) = (outline.title, outline.body);
            writeln!(headings, "({key:?}, {title:?}, &{body:?}),")?;
            writeln!(
                bundle,
                "{key:?} => Some(include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {include:?}))),"
            )?;
        }
    }
    writeln!(headings, "];")?;
    writeln!(bundle, "_ => None, }} }}")
}
