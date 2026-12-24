use super::*;

#[test]
fn accept_words_with_parts() {
    let mut words = PostWords {
        first_line: "Decaf is here".to_string(),
        ..PostWords::default()
    };
    assert!(!has_parts(&words));
    words.text = "  ".to_string();
    assert!(!has_parts(&words));
    words.text = "On Friday".to_string();
    assert!(has_parts(&words));
}
