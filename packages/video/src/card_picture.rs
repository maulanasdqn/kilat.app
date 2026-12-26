use image::codecs::jpeg::JpegEncoder;
use image::imageops::{resize, FilterType};
use image::{Rgb, RgbImage};
use kilat_core::infrastructure::picture_size::build_filled_picture;

use crate::card_letters::Weight;
use crate::card_look::{CardBlock, CardFace, CardLetters, CARD_HEIGHT, CARD_WIDTH};
use crate::paint::Paint;

const JPEG_QUALITY: u8 = 92;
const LIGHT_SHADE: f32 = 0.28;
const FULL_SHADE: f32 = 0.6;
const SHADE_EDGE: f32 = 150.0;
const SMALL_SHARE: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardSize {
    Full,
    Small,
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn add_part(old: u8, new: u8, share: f32) -> u8 {
    let mixed = f32::from(old) * (1.0 - share) + f32::from(new) * share;
    mixed.round().clamp(0.0, 255.0) as u8
}

fn add_paint(pixel: &mut Rgb<u8>, paint: Paint, share: f32) {
    for (old, new) in pixel.0.iter_mut().zip(paint.0) {
        *old = add_part(*old, new, share);
    }
}

fn find_shade(row: f32, blocks: &[CardBlock]) -> f32 {
    let distances = blocks.iter().map(|block| {
        let end = block.top + block.measure_height();
        (block.top - row).max(row - end).max(0.0)
    });
    let nearest = distances.fold(SHADE_EDGE, f32::min);
    FULL_SHADE - (FULL_SHADE - LIGHT_SHADE) * nearest / SHADE_EDGE
}

fn build_back(photo: &[u8], blocks: &[CardBlock]) -> Option<RgbImage> {
    let size = (u32::from(CARD_WIDTH), u32::from(CARD_HEIGHT));
    let mut picture = build_filled_picture(photo, size)?;
    for (row, pixels) in (0..CARD_HEIGHT).zip(picture.rows_mut()) {
        let shade = find_shade(f32::from(row), blocks);
        for pixel in pixels {
            add_paint(pixel, Paint::BLACK, shade);
        }
    }
    Some(picture)
}

fn render_block(picture: &mut RgbImage, letters: &CardLetters, block: &CardBlock) {
    let letters = match block.weight {
        Weight::Bold => &letters.bold,
        Weight::Semibold => &letters.semibold,
    };
    for (place, (line, _)) in block.lines.iter().enumerate() {
        let spot = (block.size, CardBlock::find_left(), block.find_base(place));
        letters.render_line(line, spot, |(across, down), share| {
            let place = (u32::try_from(across), u32::try_from(down));
            let (Ok(across), Ok(down)) = place else {
                return;
            };
            if let Some(pixel) = picture.get_pixel_mut_checked(across, down) {
                add_paint(pixel, block.paint, share);
            }
        });
    }
}

pub fn build_card_picture(
    face: &CardFace,
    photo: Option<&[u8]>,
    size: CardSize,
) -> Option<Vec<u8>> {
    let letters = CardLetters::load()?;
    let blocks = letters.build_blocks(face);
    let (width, height) = (u32::from(CARD_WIDTH), u32::from(CARD_HEIGHT));
    let mut picture = match photo {
        Some(photo) => build_back(photo, &blocks)?,
        None => RgbImage::from_pixel(width, height, Rgb(face.back.0)),
    };
    for block in &blocks {
        render_block(&mut picture, &letters, block);
    }
    if size == CardSize::Small {
        let (width, height) = (width / SMALL_SHARE, height / SMALL_SHARE);
        picture = resize(&picture, width, height, FilterType::Triangle);
    }
    let mut bytes = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY);
    picture.write_with_encoder(encoder).ok()?;
    Some(bytes)
}

pub fn can_show_text(text: &str) -> bool {
    CardLetters::load().is_some_and(|letters| letters.has_letters(text))
}

#[cfg(test)]
#[path = "card_picture_tests.rs"]
mod tests;
