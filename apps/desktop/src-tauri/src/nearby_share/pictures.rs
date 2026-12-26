//! Reads received pictures: upright pixels for the clipboard and a small still for the card.

use std::io::Cursor;
use std::path::Path;

use base64::{engine::general_purpose::STANDARD, Engine};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

const MAX_DECODED_BYTES: u64 = 512 * 1024 * 1024;
const THUMBNAIL_EDGE: u32 = 360;
const THUMBNAIL_QUALITY: u8 = 82;

/// Decodes a JPEG or PNG, turned the way the phone held it. Other formats give `None`.
pub fn read_upright(path: &Path) -> Option<DynamicImage> {
    let mut reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODED_BYTES);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    let orientation = decoder.orientation().ok()?;
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(orientation);
    Some(picture)
}

/// A small still as a data URL, keeping transparency when the picture has any.
pub fn thumbnail(picture: &DynamicImage) -> Option<String> {
    let small = if picture.width().max(picture.height()) > THUMBNAIL_EDGE {
        picture.thumbnail(THUMBNAIL_EDGE, THUMBNAIL_EDGE)
    } else {
        picture.clone()
    };
    let mut bytes = Vec::new();
    let mime = if small.color().has_alpha() {
        small
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .ok()?;
        "image/png"
    } else {
        JpegEncoder::new_with_quality(&mut bytes, THUMBNAIL_QUALITY)
            .encode_image(&small.to_rgb8())
            .ok()?;
        "image/jpeg"
    };
    Some(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}
