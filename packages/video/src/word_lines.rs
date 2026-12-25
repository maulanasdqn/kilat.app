const SIZES: [u32; 7] = [100, 88, 76, 66, 58, 50, 42];
const LINE_PERCENT: u32 = 121;
const SPACE: f64 = 0.24;
const UNITS: [&str; 17] = [
    "g", "kg", "mg", "oz", "lb", "lbs", "ml", "cl", "l", "cm", "mm", "m", "km", "ft", "%",
    "\u{20ac}", "h",
];
const FIRST_WIDE_LETTER: char = '\u{1100}';
const RIGHT_TO_LEFT: [std::ops::RangeInclusive<char>; 2] =
    ['\u{0590}'..='\u{08FF}', '\u{FB1D}'..='\u{FEFC}'];

#[derive(Debug, Clone, Copy)]
pub struct Room {
    pub width: u32,
    pub height: u32,
    pub size: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordBlock {
    pub lines: Vec<String>,
    pub size: u32,
}

pub fn find_line_height(size: u32) -> u32 {
    size * LINE_PERCENT / 100
}

pub fn is_right_to_left(words: &str) -> bool {
    let first = words.chars().find(|letter| letter.is_alphabetic());
    first.is_some_and(|letter| RIGHT_TO_LEFT.iter().any(|range| range.contains(&letter)))
}

fn is_unit(word: &str) -> bool {
    let word = word.trim_end_matches(|letter: char| letter.is_ascii_punctuation() && letter != '%');
    UNITS.contains(&word.to_lowercase().as_str())
}

fn list_words(words: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        match parts.last_mut() {
            Some(last) if is_unit(word) && last.ends_with(|letter: char| letter.is_numeric()) => {
                last.push(' ');
                last.push_str(word);
            }
            _ => parts.push(word.to_string()),
        }
    }
    parts
}

fn is_wide(letter: char) -> bool {
    letter >= FIRST_WIDE_LETTER && !RIGHT_TO_LEFT.iter().any(|range| range.contains(&letter))
}

fn measure_letter(letter: char) -> f64 {
    match letter {
        ' ' => SPACE,
        letter if is_wide(letter) => 1.0,
        'i' | 'j' | 'l' | 'I' => 0.28,
        '.' | ',' | ':' | ';' | '\'' | '!' | '|' => 0.34,
        'f' | 'r' | 't' | '(' | ')' | '/' => 0.41,
        '-' | '"' => 0.55,
        'm' | 'w' => 0.91,
        'M' | 'W' | '%' | '@' => 1.04,
        letter if letter.is_uppercase() => 0.74,
        letter if letter.is_numeric() => 0.66,
        _ => 0.61,
    }
}

fn measure_word(word: &str) -> f64 {
    word.chars().map(measure_letter).sum()
}

fn list_parts(word: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for letter in word.chars() {
        match parts.last_mut() {
            Some(part) if !is_wide(letter) => part.push(letter),
            _ => parts.push(letter.to_string()),
        }
    }
    parts
}

fn build_lines(words: &str, width: f64) -> (Vec<String>, bool) {
    let mut lines: Vec<(String, f64)> = Vec::new();
    let mut has_room = true;
    for word in list_words(words) {
        for (index, part) in list_parts(&word).iter().enumerate() {
            let (gap, space) = if index == 0 { (" ", SPACE) } else { ("", 0.0) };
            let length = measure_word(part);
            has_room &= length <= width;
            match lines.last_mut() {
                Some((line, used)) if *used + space + length <= width => {
                    line.push_str(gap);
                    line.push_str(part);
                    *used += space + length;
                }
                _ => lines.push((part.clone(), length)),
            }
        }
    }
    (lines.into_iter().map(|(line, _)| line).collect(), has_room)
}

impl WordBlock {
    pub fn build(words: &str, room: Room) -> Self {
        let mut block = Self {
            lines: Vec::new(),
            size: room.size,
        };
        let smaller = SIZES.into_iter().filter(|size| *size < room.size);
        for size in std::iter::once(room.size).chain(smaller) {
            let width = f64::from(room.width) / f64::from(size);
            let (lines, has_room) = build_lines(words, width);
            block = Self { lines, size };
            if has_room && block.find_height() <= room.height {
                break;
            }
        }
        block
    }

    pub fn find_height(&self) -> u32 {
        let count = u32::try_from(self.lines.len()).unwrap_or(1);
        count * find_line_height(self.size)
    }
}

#[cfg(test)]
#[path = "word_lines_tests.rs"]
mod tests;
