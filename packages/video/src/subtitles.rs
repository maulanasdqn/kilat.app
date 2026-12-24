use std::fmt::Write;

use kilat_core::domain::scene::Scene;

const HEAD: &str = "[Script Info]
ScriptType: v4.00+
PlayResX: 1080
PlayResY: 1920
WrapStyle: 0
ScaledBorderAndShadow: yes

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, \
Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, \
Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Words,Inter,72,&H00FFFFFF,&H00FFFFFF,&H40000000,&H40000000,-1,0,0,0,100,100,0,0,4,0,36,2,\
90,90,380,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
";
const SMALL_WORDS: &str = "{\\fs58}";
const MANY_LETTERS: usize = 90;
const WORD_JOINER: char = '\u{2060}';
const SECONDS_IN_MINUTE: usize = 60;

fn format_time(seconds: usize) -> String {
    let (minutes, rest) = (seconds / SECONDS_IN_MINUTE, seconds % SECONDS_IN_MINUTE);
    format!("0:{minutes:02}:{rest:02}.00")
}

fn encode_words(words: &str) -> String {
    let mut text = String::new();
    for letter in words.chars() {
        match letter {
            '{' | '}' => {
                text.push('\\');
                text.push(letter);
            }
            '\\' => {
                text.push(letter);
                text.push(WORD_JOINER);
            }
            letter if letter.is_control() => text.push(' '),
            letter => text.push(letter),
        }
    }
    text
}

pub fn build_subtitles<'a>(scenes: impl Iterator<Item = &'a Scene>) -> String {
    let mut text = HEAD.to_string();
    let mut start = 0;
    for scene in scenes {
        let end = start + scene.seconds;
        let is_long = scene.words.chars().count() > MANY_LETTERS;
        let size = if is_long { SMALL_WORDS } else { "" };
        let words = encode_words(&scene.words);
        let (from, to) = (format_time(start), format_time(end));
        let _ = writeln!(text, "Dialogue: 0,{from},{to},Words,,0,0,0,,{size}{words}");
        start = end;
    }
    text
}

#[cfg(test)]
#[path = "subtitles_tests.rs"]
mod tests;
