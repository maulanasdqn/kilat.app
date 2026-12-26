use crate::card_letters::{Letters, Weight};
use crate::card_lines::{build_block, BlockRoom, SIDE};
pub use crate::card_lines::{CardBlock, CARD_HEIGHT, CARD_WIDTH};
use crate::paint::Paint;

const GAP: f32 = 56.0;
const NAME_SIZES: [u8; 3] = [58, 50, 42];
const HOOK_SIZES: [u8; 9] = [131, 120, 110, 100, 90, 80, 70, 60, 50];
const LARGE_SIZES: [u8; 8] = [112, 104, 96, 88, 80, 70, 60, 50];
const SMALL_SIZES: [u8; 4] = [62, 56, 50, 44];
const GOOD_CONTRAST: f64 = 4.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardPart {
    First,
    Middle,
    Last,
}

#[derive(Debug, Clone, Copy)]
pub struct CardFace<'a> {
    pub large: &'a str,
    pub small: &'a str,
    pub brand: &'a str,
    pub part: CardPart,
    pub back: Paint,
    pub accents: &'a [Paint],
    pub has_photo: bool,
}

pub struct CardLetters {
    pub bold: Letters,
    pub semibold: Letters,
}

impl CardLetters {
    pub fn load() -> Option<Self> {
        Some(Self {
            bold: Letters::load(Weight::Bold)?,
            semibold: Letters::load(Weight::Semibold)?,
        })
    }

    pub fn has_letters(&self, text: &str) -> bool {
        self.bold.has_letters(text) && self.semibold.has_letters(text)
    }

    fn build_small(&self, text: &str) -> CardBlock {
        let room = BlockRoom {
            sizes: &SMALL_SIZES,
            height: 260.0,
            line_share: 1.32,
            most_lines: 3,
        };
        build_block((&self.semibold, Weight::Semibold), text, room)
    }

    fn build_name(&self, face: &CardFace) -> CardBlock {
        let name: String = if face.part != CardPart::Middle && self.has_letters(face.brand) {
            face.brand.to_string()
        } else {
            String::new()
        };
        let room = BlockRoom {
            sizes: &NAME_SIZES,
            height: 160.0,
            line_share: 1.4,
            most_lines: 1,
        };
        build_block((&self.semibold, Weight::Semibold), &name, room)
    }

    fn build_large(&self, face: &CardFace, (from, to): (f32, f32)) -> CardBlock {
        let is_middle = face.part == CardPart::Middle;
        let room = BlockRoom {
            sizes: if is_middle { &LARGE_SIZES } else { &HOOK_SIZES },
            height: to - from,
            line_share: 1.19,
            most_lines: 8,
        };
        let large = build_block((&self.bold, Weight::Bold), face.large, room);
        let free = (to - from - large.measure_height()).max(0.0);
        let top = if is_middle { from } else { from + free / 2.0 };
        CardBlock { top, ..large }
    }

    pub fn build_blocks(&self, face: &CardFace) -> Vec<CardBlock> {
        let (small, name) = (self.build_small(face.small), self.build_name(face));
        let bottom = f32::from(CARD_HEIGHT) - SIDE;
        let small_top = bottom - small.measure_height();
        let from = if name.lines.is_empty() {
            SIDE
        } else {
            SIDE + name.measure_height() + GAP
        };
        let to = if small.lines.is_empty() {
            bottom
        } else {
            small_top - GAP
        };
        let (words, accent) = face.find_paints();
        let large = self.build_large(face, (from, to));
        let blocks = [(name, SIDE, accent), (small, small_top, words)];
        let blocks = blocks.map(|(block, top, paint)| CardBlock {
            paint,
            top,
            ..block
        });
        let [name, small] = blocks;
        let large = CardBlock {
            paint: words,
            ..large
        };
        let blocks = [name, large, small].into_iter();
        blocks.filter(|block| !block.lines.is_empty()).collect()
    }
}

impl CardFace<'_> {
    fn find_paints(&self) -> (Paint, Paint) {
        if self.has_photo {
            return (Paint::WHITE, Paint::WHITE);
        }
        let words = self.back.find_words_paint();
        let mut accents = self.accents.iter();
        let accent = accents
            .find(|paint| paint.find_contrast(self.back) >= GOOD_CONTRAST && !paint.is_plain());
        (words, accent.copied().unwrap_or(words))
    }
}

#[cfg(test)]
#[path = "card_look_tests.rs"]
mod tests;
