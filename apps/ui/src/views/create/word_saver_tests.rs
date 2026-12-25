use super::*;

#[test]
fn accept_words_with_parts() {
    let mut words = PostWords {
        first_line: "Decaf is here".to_string(),
        ..PostWords::default()
    };
    assert!(!can_save(&words, false));
    words.text = "  ".to_string();
    assert!(!can_save(&words, false));
    assert!(can_save(&words, true));
    words.text = "On Friday".to_string();
    assert!(can_save(&words, false));
}
