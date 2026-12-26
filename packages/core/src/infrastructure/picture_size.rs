use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{overlay, FilterType};
use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbImage, Rgba, RgbaImage,
};

use crate::domain::media::MediaObject;

pub const SMALL_WIDTH: u32 = 640;
pub const SQUARE_SIDE: u32 = 216;
pub const WIDE_SHAPE: (u32, u32) = (1050, 600);
const MAX_HEIGHT: u32 = 1600;
const MAX_SIDE: u32 = 8000;
const MAX_MEMORY: u64 = 96 * 1024 * 1024;
const JPEG_QUALITY: u8 = 78;
const FRAME: (u32, u32) = (1080, 1920);
const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const EDGE_SIDE: u32 = 48;
const FULL_ALPHA: u8 = 255;

pub fn build_small_picture(bytes: &[u8]) -> Option<MediaObject> {
    let picture = read_picture(bytes)?;
    let picture = if picture.width() > SMALL_WIDTH || picture.height() > MAX_HEIGHT {
        picture.resize(SMALL_WIDTH, MAX_HEIGHT, FilterType::Triangle)
    } else {
        picture
    };
    write_picture(&picture)
}

pub fn build_square_picture(bytes: &[u8]) -> Option<MediaObject> {
    let picture = read_picture(bytes)?;
    write_picture(&picture.resize_to_fill(SQUARE_SIDE, SQUARE_SIDE, FilterType::Triangle))
}

pub fn build_wide_picture(bytes: &[u8]) -> Option<MediaObject> {
    let picture = read_picture(bytes)?;
    write_picture(&picture.resize_to_fill(WIDE_SHAPE.0, WIDE_SHAPE.1, FilterType::Triangle))
}

fn write_picture(picture: &DynamicImage) -> Option<MediaObject> {
    if has_clear_pixels(picture) {
        return write_png(picture);
    }
    write_jpeg(picture)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlainPicture {
    pub bytes: Vec<u8>,
    pub shape: PictureShape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PictureShape {
    pub width: u32,
    pub height: u32,
    pub edge: [u8; 3],
}

fn find_edge_color(picture: &DynamicImage) -> [u8; 3] {
    let small = picture.thumbnail_exact(EDGE_SIDE, EDGE_SIDE).to_rgb8();
    let last = EDGE_SIDE - 1;
    let rows = small.enumerate_pixels();
    let edge = rows.filter(|(across, down, _)| {
        [across, down]
            .iter()
            .any(|place| **place == 0 || **place == last)
    });
    let edge: Vec<[u8; 3]> = edge.map(|(_, _, pixel)| pixel.0).collect();
    [0, 1, 2].map(|part| {
        let mut values: Vec<u8> = edge
            .iter()
            .filter_map(|color| color.get(part).copied())
            .collect();
        values.sort_unstable();
        values.get(values.len() / 2).copied().unwrap_or_default()
    })
}

fn read_plain(bytes: &[u8]) -> Option<DynamicImage> {
    let picture = read_picture(bytes)?;
    let picture = if picture.width() > FRAME.0 || picture.height() > FRAME.1 {
        picture.resize(FRAME.0, FRAME.1, FilterType::Triangle)
    } else {
        picture
    };
    let mut plain = RgbaImage::from_pixel(picture.width(), picture.height(), WHITE);
    overlay(&mut plain, &picture, 0, 0);
    Some(DynamicImage::from(DynamicImage::from(plain).to_rgb8()))
}

fn build_shape(plain: &DynamicImage) -> PictureShape {
    PictureShape {
        width: plain.width(),
        height: plain.height(),
        edge: find_edge_color(plain),
    }
}

pub fn read_picture_shape(bytes: &[u8]) -> Option<PictureShape> {
    read_plain(bytes).as_ref().map(build_shape)
}

pub fn build_plain_picture(bytes: &[u8]) -> Option<PlainPicture> {
    let plain = read_plain(bytes)?;
    Some(PlainPicture {
        bytes: write_png(&plain)?.bytes,
        shape: build_shape(&plain),
    })
}

pub fn build_filled_picture(bytes: &[u8], (width, height): (u32, u32)) -> Option<RgbImage> {
    let picture = read_picture(bytes)?;
    let filled = picture.resize_to_fill(width, height, FilterType::Triangle);
    let mut plain = RgbaImage::from_pixel(width, height, WHITE);
    overlay(&mut plain, &filled, 0, 0);
    Some(DynamicImage::from(plain).to_rgb8())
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
