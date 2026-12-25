use image::{Rgb, RgbImage, Rgba, RgbaImage};

use super::*;

fn write_test(picture: &DynamicImage) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let _ = picture.write_to(&mut bytes, ImageFormat::Png);
    bytes.into_inner()
}

fn read_size(object: &MediaObject) -> Option<(u32, u32)> {
    let picture = image::load_from_memory(&object.bytes).ok()?;
    Some((picture.width(), picture.height()))
}

#[test]
fn build_jpeg_of_photo() {
    let photo = RgbImage::from_pixel(1200, 900, Rgb([180, 90, 30]));
    let small = build_small_picture(&write_test(&photo.into()));
    assert_eq!(small.as_ref().and_then(read_size), Some((640, 480)));
    assert_eq!(
        small.map(|small| small.content_type),
        Some("image/jpeg".into())
    );
}

#[test]
fn build_png_of_logo() {
    let logo = RgbaImage::from_pixel(1280, 640, Rgba([20, 20, 20, 0]));
    let small = build_small_picture(&write_test(&logo.into()));
    assert_eq!(small.as_ref().and_then(read_size), Some((640, 320)));
    assert_eq!(
        small.map(|small| small.content_type),
        Some("image/png".into())
    );
}

#[test]
fn build_square_photo() {
    let photo = RgbImage::from_pixel(600, 1200, Rgb([180, 90, 30]));
    let square = build_square_picture(&write_test(&photo.into()));
    let size = square.as_ref().and_then(read_size);
    assert_eq!(size, Some((SQUARE_SIDE, SQUARE_SIDE)));
    assert_eq!(build_square_picture(b"<svg></svg>"), None);
}

#[test]
fn build_wide_photo() {
    for (width, height) in [(1080, 1920), (300, 300)] {
        let photo = RgbImage::from_pixel(width, height, Rgb([180, 90, 30]));
        let wide = build_wide_picture(&write_test(&photo.into()));
        assert_eq!(wide.as_ref().and_then(read_size), Some(WIDE_SHAPE));
    }
}

#[test]
fn reject_other_files() {
    assert_eq!(build_small_picture(b"<svg></svg>"), None);
    assert_eq!(build_small_picture(b""), None);
    let wide = RgbImage::new(MAX_SIDE + 1, 1);
    assert_eq!(build_small_picture(&write_test(&wide.into())), None);
}

#[test]
fn find_color_of_edge() {
    let photo = RgbImage::from_fn(400, 400, |across, down| {
        let is_middle = (100..300).contains(&across) && (100..300).contains(&down);
        Rgb(if is_middle {
            [20, 90, 200]
        } else {
            [250, 240, 230]
        })
    });
    let bytes = write_test(&photo.into());
    let plain = build_plain_picture(&bytes).expect("The picture is missing.");
    let shape = plain.shape;
    assert_eq!((shape.width, shape.height), (400, 400));
    assert_eq!(shape.edge, [250, 240, 230]);
    assert_eq!(read_picture_shape(&bytes), Some(shape));
    assert_eq!(read_picture_shape(b"no picture"), None);
}
