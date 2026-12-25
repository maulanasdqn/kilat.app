use std::fmt::Write;

use crate::paint::Paint;
use crate::scene_look::{SceneLook, TextRow};
use crate::word_lines::find_line_height;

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
Style: Words,Inter,121,&H00FFFFFF,&H00FFFFFF,&H00000000,&H00000000,-1,0,0,0,100,100,0,0,1,0,0,1,\
50,50,0,1

[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
";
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

fn write_row(row: &TextRow, paint: Paint) -> String {
    let lines: Vec<String> = row
        .block
        .lines
        .iter()
        .map(|line| encode_words(line))
        .collect();
    let (left, top) = row.place;
    let (anchor, weight) = (row.anchor as u8, row.weight);
    let size = find_line_height(row.block.size);
    let color = paint.format_subtitle();
    let words = lines.join("\\N");
    format!("{{\\an{anchor}\\pos({left},{top})\\fs{size}\\b{weight}\\c{color}}}{words}")
}

pub fn build_subtitles(looks: &[(SceneLook, usize)]) -> String {
    let mut text = HEAD.to_string();
    let mut start = 0;
    for (look, seconds) in looks {
        let end = start + seconds;
        let (from, to) = (format_time(start), format_time(end));
        for row in &look.rows {
            let words = write_row(row, look.paint);
            let _ = writeln!(text, "Dialogue: 0,{from},{to},Words,,0,0,0,,{words}");
        }
        start = end;
    }
    text
}

#[cfg(test)]
#[path = "subtitles_tests.rs"]
mod tests;
