use std::io::Cursor;

use image::{DynamicImage, ImageFormat};

use super::*;
use crate::card_look::CardPart;

const YELLOW: Paint = Paint([232, 176, 74]);

fn build_face(has_photo: bool) -> CardFace<'static> {
    CardFace {
        large: "Your grinder matters more than your beans",
        small: "Swipe",
        brand: "Northbeam Coffee",
        part: CardPart::First,
        back: YELLOW,
        accents: &[YELLOW],
        has_photo,
    }
}

fn build_photo() -> Vec<u8> {
    let photo = RgbImage::from_pixel(400, 300, Rgb([255; 3]));
    let mut bytes = Cursor::new(Vec::new());
    let photo = DynamicImage::from(photo);
    photo
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("The photo is not valid.");
    bytes.into_inner()
}

fn read_card(face: &CardFace, photo: Option<&[u8]>, size: CardSize) -> RgbImage {
    let bytes = build_card_picture(face, photo, size).expect("The card is empty.");
    let picture = image::load_from_memory(&bytes).expect("The card is not a picture.");
    picture.to_rgb8()
}

#[test]
fn render_plain_card() {
    let picture = read_card(&build_face(false), None, CardSize::Full);
    assert_eq!(picture.dimensions(), (1080, 1350));
    let dark = picture.pixels().filter(|pixel| pixel.0[0] < 40).count();
    assert!(dark > 20_000, "{dark}");
    let edge = picture.enumerate_pixels();
    let mut edge = edge
        .filter(|(across, down, _)| *across < 80 || *across > 1_000 || *down < 80 || *down > 1_270);
    assert!(edge.all(|(_, _, pixel)| pixel.0[0] > 200));
    let small = read_card(&build_face(false), None, CardSize::Small);
    assert_eq!(small.dimensions(), (540, 675));
}

#[test]
fn show_words_on_photo() {
    let photo = build_photo();
    let face = build_face(true);
    let picture = read_card(&face, Some(&photo), CardSize::Full);
    let letters = CardLetters::load().expect("The fonts are not valid.");
    for block in letters.build_blocks(&face) {
        let rows = [block.top + 1.0, block.top + block.measure_height() - 1.0];
        for row in
            (0..CARD_HEIGHT).filter(|row| f32::from(*row) > rows[0] && f32::from(*row) < rows[1])
        {
            let pixel = picture.get_pixel(20, u32::from(row));
            assert!(Paint(pixel.0).find_contrast(Paint::WHITE) >= 4.5, "{row}");
        }
    }
    assert!(build_card_picture(&face, Some(b"nothing"), CardSize::Full).is_none());
}
