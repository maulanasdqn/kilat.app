use std::io::Cursor;

use image::{ImageFormat, Rgba, RgbaImage};

use crate::paint::Paint;
use crate::scene_look::{Cover, FRAME_HEIGHT};

const SHADE_RISE: u32 = 420;
const WORDS_SHADE: u32 = 179;
const LAST_SHADE: u32 = 242;
const CORNER: f32 = 24.0;
const FULL_ALPHA: f32 = 255.0;

fn find_shade(down: u32, height: u32) -> u8 {
    let shade = if down < SHADE_RISE {
        WORDS_SHADE * down / SHADE_RISE
    } else {
        let rest = (height - SHADE_RISE).max(1);
        WORDS_SHADE + (LAST_SHADE - WORDS_SHADE) * (down - SHADE_RISE) / rest
    };
    u8::try_from(shade).unwrap_or(u8::MAX)
}

pub fn find_shade_top(words_top: u32) -> u32 {
    words_top.saturating_sub(SHADE_RISE)
}

fn build_shade(words_top: u32) -> RgbaImage {
    let height = FRAME_HEIGHT - find_shade_top(words_top);
    RgbaImage::from_fn(1, height, |_, down| {
        Rgba([0, 0, 0, find_shade(down, height)])
    })
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn build_corners(back: Paint, side: u32) -> RgbaImage {
    let [red, green, blue] = back.0;
    let half = side as f32 / 2.0;
    let find_far = |place: u32| ((place as f32 + 0.5 - half).abs() - (half - CORNER)).max(0.0);
    RgbaImage::from_fn(side, side, |across, down| {
        let far = find_far(across).hypot(find_far(down));
        let alpha = (far - CORNER + 0.5).clamp(0.0, 1.0) * FULL_ALPHA;
        Rgba([red, green, blue, alpha as u8])
    })
}

pub fn write_cover(cover: Cover, (back, side): (Paint, u32)) -> Option<Vec<u8>> {
    let picture = match cover {
        Cover::Shade { words_top } => build_shade(words_top),
        Cover::Corners => build_corners(back, side),
    };
    let mut bytes = Cursor::new(Vec::new());
    picture.write_to(&mut bytes, ImageFormat::Png).ok()?;
    Some(bytes.into_inner())
}

#[cfg(test)]
#[path = "scene_cover_tests.rs"]
mod tests;
