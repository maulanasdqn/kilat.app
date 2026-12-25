use kilat_core::domain::file_brand::FileBrand;
use kilat_core::infrastructure::picture_size::PictureShape;

use crate::end_look::build_end_look;
use crate::paint::Paint;
use crate::word_lines::{is_right_to_left, Room, WordBlock};

pub const FRAME_WIDTH: u32 = 1080;
pub const FRAME_HEIGHT: u32 = 1920;
const SIDE: u32 = 84;
pub(crate) const TOP: u32 = 269;
pub(crate) const BOTTOM: u32 = 1536;
pub(crate) const WORDS_WIDTH: u32 = FRAME_WIDTH - 2 * SIDE;
const WORDS_SIZE: u32 = 100;
pub(crate) const PHOTO_GAP: u32 = 72;
const TALLEST_WORDS: u32 = 700;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    BottomLeft = 1,
    BottomRight = 3,
    MiddleLeft = 4,
    MiddleRight = 6,
    TopCenter = 8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextRow {
    pub block: WordBlock,
    pub anchor: Anchor,
    pub place: (u32, u32),
    pub weight: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhotoBox {
    pub place: (u32, u32),
    pub size: (u32, u32),
    pub has_motion: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cover {
    Shade { words_top: u32 },
    Corners,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneLook {
    pub back: Paint,
    pub paint: Paint,
    pub photo: Option<PhotoBox>,
    pub cover: Option<Cover>,
    pub rows: Vec<TextRow>,
}

fn build_side_row(block: WordBlock, (words, bottom): (&str, u32)) -> TextRow {
    let (anchor, left) = if is_right_to_left(words) {
        (Anchor::BottomRight, FRAME_WIDTH - SIDE)
    } else {
        (Anchor::BottomLeft, SIDE)
    };
    TextRow {
        block,
        anchor,
        place: (left, bottom),
        weight: 700,
    }
}

pub(crate) fn build_words(words: &str, height: u32) -> WordBlock {
    let room = Room {
        width: WORDS_WIDTH,
        height,
        size: WORDS_SIZE,
    };
    WordBlock::build(words, room)
}

fn build_tall_look(words: &str) -> SceneLook {
    let block = build_words(words, TALLEST_WORDS);
    let words_top = BOTTOM - block.find_height();
    SceneLook {
        back: Paint::BLACK,
        paint: Paint::WHITE,
        photo: Some(PhotoBox {
            place: (0, 0),
            size: (FRAME_WIDTH, FRAME_HEIGHT),
            has_motion: true,
        }),
        cover: Some(Cover::Shade { words_top }),
        rows: vec![build_side_row(block, (words, BOTTOM))],
    }
}

fn build_wide_look(words: &str, picture: &PictureShape) -> SceneLook {
    let full = FRAME_WIDTH * picture.height / picture.width.max(1);
    let room = FRAME_HEIGHT - TOP - PHOTO_GAP - full.min(FRAME_WIDTH);
    let block = build_words(words, room.min(TALLEST_WORDS));
    let used = block.find_height() + PHOTO_GAP;
    let free = (BOTTOM - TOP).saturating_sub(used + full) / 2;
    let photo_top = TOP + free + used;
    let height = full.clamp(1, FRAME_HEIGHT - photo_top);
    let back = Paint(picture.edge);
    SceneLook {
        back,
        paint: back.find_words_paint(),
        photo: Some(PhotoBox {
            place: (0, photo_top),
            size: (FRAME_WIDTH, height),
            has_motion: true,
        }),
        cover: None,
        rows: vec![build_side_row(block, (words, photo_top - PHOTO_GAP))],
    }
}

fn build_plain_look(words: &str, brand: Option<&FileBrand>) -> SceneLook {
    let back = find_brand_paint(brand);
    let row = build_side_row(build_words(words, BOTTOM - TOP), (words, 0));
    let anchor = match row.anchor {
        Anchor::BottomRight => Anchor::MiddleRight,
        _ => Anchor::MiddleLeft,
    };
    let place = (row.place.0, u32::midpoint(TOP, BOTTOM));
    SceneLook {
        back,
        paint: back.find_words_paint(),
        photo: None,
        cover: None,
        rows: vec![TextRow {
            anchor,
            place,
            ..row
        }],
    }
}

pub(crate) fn find_brand_paint(brand: Option<&FileBrand>) -> Paint {
    let color = brand.and_then(|brand| brand.color);
    color.map_or(Paint::DARK, Paint)
}

impl SceneLook {
    pub fn build(
        words: &str,
        picture: Option<&PictureShape>,
        (brand, is_end): (Option<&FileBrand>, bool),
    ) -> Self {
        if let Some(brand) = brand.filter(|_| is_end) {
            return build_end_look(words, (picture.is_some(), brand));
        }
        match picture {
            Some(picture) if picture.height * 2 >= picture.width * 3 => build_tall_look(words),
            Some(picture) => build_wide_look(words, picture),
            None => build_plain_look(words, brand),
        }
    }
}

#[cfg(test)]
#[path = "scene_look_tests.rs"]
mod tests;
