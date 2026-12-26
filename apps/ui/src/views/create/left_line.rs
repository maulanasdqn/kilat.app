use crate::api::left_words::LeftWords;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftText {
    pub title: String,
    pub detail: &'static str,
    pub action: &'static str,
}

pub fn build_left_text(left: &LeftWords) -> Option<LeftText> {
    let marked: Vec<String> = left.words.iter().map(|word| format!("“{word}”")).collect();
    let (last, others) = marked.split_last()?;
    let action = if left.lines.len() > 1 {
        "Write those lines again"
    } else {
        "Write that line again"
    };
    let (title, detail) = if others.is_empty() {
        (format!("This post says {last}"), "You leave this word out")
    } else {
        let others = others.join(", ");
        let title = format!("This post says {others} and {last}");
        (title, "You leave these words out")
    };
    Some(LeftText {
        title,
        detail,
        action,
    })
}

#[cfg(test)]
#[path = "left_line_tests.rs"]
mod tests;
