use super::*;
use crate::api::left_words::WordLine;

fn build_text(words: &[&str], lines: &[WordLine]) -> Option<LeftText> {
    build_left_text(&LeftWords {
        words: words.iter().map(ToString::to_string).collect(),
        lines: lines.to_vec(),
        pictures: Vec::new(),
    })
}

#[test]
fn write_card_of_word() {
    assert_eq!(build_text(&[], &[]), None);
    let text = build_text(&["cheap"], &[WordLine::Text]).expect("One word has a card.");
    assert_eq!(text.title, "This post says “cheap”");
    assert_eq!(text.detail, "You leave this word out");
    assert_eq!(text.action, "Write that line again");
}

#[test]
fn write_card_of_words() {
    let lines = [WordLine::FirstLine, WordLine::Text];
    let text = build_text(&["cheap", "best", "free"], &lines).expect("Three words have a card.");
    assert_eq!(text.title, "This post says “cheap”, “best” and “free”");
    assert_eq!(text.detail, "You leave these words out");
    assert_eq!(text.action, "Write those lines again");
}

#[test]
fn write_card_of_picture() {
    let left = LeftPicture {
        place: 3,
        words: vec!["Monday".to_string()],
    };
    let text = build_picture_text(&left).expect("One word has a card.");
    assert_eq!(text.title, "Picture 4 says “Monday”");
    assert_eq!(text.detail, "You leave this word out");
    assert_eq!(text.action, "Change this picture");
}
