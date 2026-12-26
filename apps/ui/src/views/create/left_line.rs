use crate::api::left_words::LeftPicture;
use crate::api::left_words::LeftWords;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftText {
    pub title: String,
    pub detail: &'static str,
    pub action: &'static str,
}

fn format_marked(words: &[String]) -> Option<(String, &'static str)> {
    let marked: Vec<String> = words.iter().map(|word| format!("“{word}”")).collect();
    let (last, others) = marked.split_last()?;
    if others.is_empty() {
        return Some((last.clone(), "You leave this word out"));
    }
    let others = others.join(", ");
    Some((format!("{others} and {last}"), "You leave these words out"))
}

pub fn build_left_text(left: &LeftWords) -> Option<LeftText> {
    let (marked, detail) = format_marked(&left.words)?;
    let action = if left.lines.len() > 1 {
        "Write those lines again"
    } else {
        "Write that line again"
    };
    Some(LeftText {
        title: format!("This post says {marked}"),
        detail,
        action,
    })
}

pub fn build_article_text(left: &LeftWords) -> Option<LeftText> {
    let (marked, detail) = format_marked(&left.words)?;
    Some(LeftText {
        title: format!("This article says {marked}"),
        detail,
        action: "Change this part",
    })
}

pub fn build_picture_text(left: &LeftPicture) -> Option<LeftText> {
    let (marked, detail) = format_marked(&left.words)?;
    Some(LeftText {
        title: format!("Picture {} says {marked}", left.place + 1),
        detail,
        action: "Change this picture",
    })
}

#[cfg(test)]
#[path = "left_line_tests.rs"]
mod tests;
