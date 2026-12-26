use crate::card_letters::{Letters, Weight};
use crate::paint::Paint;

pub const CARD_WIDTH: u16 = 1080;
pub const CARD_HEIGHT: u16 = 1350;
pub(crate) const SIDE: f32 = 93.0;
const BASE_SHARE: f32 = 0.36;

#[derive(Debug, Clone, PartialEq)]
pub struct CardBlock {
    pub lines: Vec<(String, f32)>,
    pub size: f32,
    pub weight: Weight,
    pub paint: Paint,
    pub top: f32,
    pub line_height: f32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct BlockRoom<'a> {
    pub(crate) sizes: &'a [u8],
    pub(crate) height: f32,
    pub(crate) line_share: f32,
    pub(crate) most_lines: usize,
}

pub(crate) fn get_room_width() -> f32 {
    f32::from(CARD_WIDTH) - 2.0 * SIDE
}

fn split_word(letters: &Letters, word: &str, width: f32) -> Vec<String> {
    let mut parts = vec![String::new()];
    for letter in word.chars() {
        let current = parts.last().cloned().unwrap_or_default();
        let longer = format!("{current}{letter}");
        if current.is_empty() || letters.measure_line(&longer) <= width {
            parts.pop();
            parts.push(longer);
        } else {
            parts.push(letter.to_string());
        }
    }
    parts
}

fn build_lines(
    letters: &Letters,
    text: &str,
    (width, can_split): (f32, bool),
) -> Option<Vec<String>> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let parts = if letters.measure_line(word) <= width {
            vec![word.to_string()]
        } else if can_split {
            split_word(letters, word, width)
        } else {
            return None;
        };
        for (place, part) in parts.into_iter().enumerate() {
            let longer = lines.last().map(|line| format!("{line} {part}"));
            let longer = longer.filter(|_| place == 0);
            match longer.filter(|line| letters.measure_line(line) <= width) {
                Some(line) => {
                    lines.pop();
                    lines.push(line);
                }
                None => lines.push(part),
            }
        }
    }
    Some(lines)
}

pub(crate) fn build_block(
    (letters, weight): (&Letters, Weight),
    text: &str,
    room: BlockRoom,
) -> CardBlock {
    let mut found = (Vec::new(), 0.0);
    let last = room.sizes.len().saturating_sub(1);
    for (place, size) in room.sizes.iter().map(|size| f32::from(*size)).enumerate() {
        let width = get_room_width() / size;
        let Some(lines) = build_lines(letters, text, (width, place == last)) else {
            continue;
        };
        let height = f32::from(count_lines(&lines)) * size * room.line_share;
        let has_room = height <= room.height && lines.len() <= room.most_lines;
        found = (lines, size);
        if has_room {
            break;
        }
    }
    let (lines, size) = found;
    let lines = lines.into_iter().map(|line| {
        let width = letters.measure_line(&line) * size;
        (line, width)
    });
    CardBlock {
        lines: lines.collect(),
        size,
        weight,
        paint: Paint::WHITE,
        top: 0.0,
        line_height: size * room.line_share,
    }
}

fn count_lines(lines: &[String]) -> u8 {
    u8::try_from(lines.len()).unwrap_or(u8::MAX)
}

impl CardBlock {
    pub fn measure_height(&self) -> f32 {
        let count = u8::try_from(self.lines.len()).unwrap_or(u8::MAX);
        f32::from(count) * self.line_height
    }

    pub fn find_base(&self, line: usize) -> f32 {
        let line = f32::from(u8::try_from(line).unwrap_or(u8::MAX));
        self.top + (line + 0.5) * self.line_height + self.size * BASE_SHARE
    }

    pub fn find_left() -> f32 {
        SIDE
    }
}
