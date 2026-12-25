use kilat_core::domain::file_brand::FileBrand;

use crate::scene_look::{
    build_words, find_brand_paint, Anchor, Cover, PhotoBox, SceneLook, TextRow, BOTTOM,
    FRAME_HEIGHT, FRAME_WIDTH, WORDS_WIDTH,
};
use crate::word_lines::{Room, WordBlock};

const END_PHOTO: u32 = 600;
const END_GAP: u32 = 84;
const END_WORDS: u32 = 360;
const LINE_GAP: u32 = 36;
const NAME_SIZE: u32 = 60;
const ADDRESS_SIZE: u32 = 54;

fn build_end_blocks(words: &str, brand: &FileBrand) -> Vec<(WordBlock, u32)> {
    let mut blocks = vec![(build_words(words, END_WORDS), 700)];
    let small = [
        (Some(&brand.name), NAME_SIZE, 500),
        (brand.address.as_ref(), ADDRESS_SIZE, 400),
    ];
    for (text, size, weight) in small {
        let room = Room {
            width: WORDS_WIDTH,
            height: size * 3 / 2,
            size,
        };
        blocks.extend(text.map(|text| (WordBlock::build(text, room), weight)));
    }
    blocks
}

pub(crate) fn build_end_look(words: &str, (has_photo, brand): (bool, &FileBrand)) -> SceneLook {
    let blocks = build_end_blocks(words, brand);
    let photo_height = if has_photo { END_PHOTO + END_GAP } else { 0 };
    let heights = blocks
        .iter()
        .map(|(block, _)| block.find_height() + LINE_GAP);
    let height = photo_height + heights.sum::<u32>() - LINE_GAP;
    let middle = FRAME_HEIGHT.saturating_sub(height) / 2;
    let top = middle.min(BOTTOM.saturating_sub(height));
    let mut line_top = top + photo_height;
    let mut rows = Vec::new();
    for (block, weight) in blocks {
        let next = line_top + block.find_height() + LINE_GAP;
        rows.push(TextRow {
            block,
            anchor: Anchor::TopCenter,
            place: (FRAME_WIDTH / 2, line_top),
            weight,
        });
        line_top = next;
    }
    let back = find_brand_paint(Some(brand));
    let photo = PhotoBox {
        place: ((FRAME_WIDTH - END_PHOTO) / 2, top),
        size: (END_PHOTO, END_PHOTO),
        has_motion: false,
    };
    SceneLook {
        back,
        paint: back.find_words_paint(),
        photo: has_photo.then_some(photo),
        cover: has_photo.then_some(Cover::Corners),
        rows,
    }
}
