//! Decoded RGBA8 image representation and PNG codec helpers.

use std::fs::{self, File};
use std::io::Cursor;
use std::path::Path;

const MAX_ICON_BYTES: u64 = 512 * 1024;

/// Decoded RGBA8 icon image ready to hand to `rsswind`.
#[derive(Debug, Clone)]
pub struct DecodedIcon {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Decodes raw PNG bytes into tight RGBA8 pixels using `png`.
#[must_use]
pub fn decode_png_bytes(bytes: &[u8]) -> Option<DecodedIcon> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let buf_size = reader.output_buffer_size()?;
    let mut buf = vec![0_u8; buf_size];
    let info = reader.next_frame(&mut buf).ok()?;
    let src = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => src.to_vec(),
        png::ColorType::Rgb => src
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => src
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => src.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some(DecodedIcon {
        width: info.width,
        height: info.height,
        rgba,
    })
}

/// Reads and decodes a PNG file if it exists and is within the icon size budget.
#[must_use]
pub fn read_png_file(path: &Path) -> Option<DecodedIcon> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_ICON_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    decode_png_bytes(&bytes)
}

/// Encodes tight RGBA8 pixels as PNG to disk.
///
/// # Errors
/// Returns an I/O or PNG encoding error if the output path cannot be written.
pub fn write_png_rgba8(path: &Path, width: u32, height: u32, rgba: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let file = File::create(path)?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| std::io::Error::other(format!("png header: {e}")))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| std::io::Error::other(format!("png write: {e}")))
}
