use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{overlay, FilterType};
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, Rgba, RgbaImage};

use crate::domain::media::MediaObject;

pub const SMALL_WIDTH: u32 = 640;
const MAX_HEIGHT: u32 = 1600;
const MAX_SIDE: u32 = 8000;
const MAX_MEMORY: u64 = 96 * 1024 * 1024;
const JPEG_QUALITY: u8 = 78;
const FRAME: (u32, u32) = (1080, 1920);
const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const FULL_ALPHA: u8 = 255;

pub fn build_small_picture(bytes: &[u8]) -> Option<MediaObject> {
    let picture = read_picture(bytes)?;
    let picture = if picture.width() > SMALL_WIDTH || picture.height() > MAX_HEIGHT {
        picture.resize(SMALL_WIDTH, MAX_HEIGHT, FilterType::Triangle)
    } else {
        picture
    };
    if has_clear_pixels(&picture) {
        return write_png(&picture);
    }
    write_jpeg(&picture)
}

pub fn build_plain_picture(bytes: &[u8]) -> Option<Vec<u8>> {
    let picture = read_picture(bytes)?;
    let picture = if picture.width() > FRAME.0 || picture.height() > FRAME.1 {
        picture.resize(FRAME.0, FRAME.1, FilterType::Triangle)
    } else {
        picture
    };
    let mut plain = RgbaImage::from_pixel(picture.width(), picture.height(), WHITE);
    overlay(&mut plain, &picture, 0, 0);
    write_png(&DynamicImage::from(DynamicImage::from(plain).to_rgb8())).map(|object| object.bytes)
}

fn read_picture(bytes: &[u8]) -> Option<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_MEMORY);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    if decoder.total_bytes() > MAX_MEMORY {
        return None;
    }
    let orientation = decoder.orientation().ok()?;
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(orientation);
    Some(picture)
}

fn has_clear_pixels(picture: &DynamicImage) -> bool {
    if !picture.color().has_alpha() {
        return false;
    }
    let pixels = picture.to_rgba8();
    let mut rows = pixels.pixels();
    rows.any(|pixel| pixel.0[3] < FULL_ALPHA)
}

fn write_png(picture: &DynamicImage) -> Option<MediaObject> {
    let mut bytes = Cursor::new(Vec::new());
    let pixels = picture.to_rgba8();
    pixels.write_to(&mut bytes, ImageFormat::Png).ok()?;
    Some(MediaObject {
        bytes: bytes.into_inner(),
        content_type: "image/png".to_string(),
    })
}

fn write_jpeg(picture: &DynamicImage) -> Option<MediaObject> {
    let mut bytes = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY);
    picture.to_rgb8().write_with_encoder(encoder).ok()?;
    Some(MediaObject {
        bytes,
        content_type: "image/jpeg".to_string(),
    })
}

#[cfg(test)]
#[path = "picture_size_tests.rs"]
mod tests;
