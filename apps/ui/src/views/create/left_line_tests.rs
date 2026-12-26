use super::*;

#[test]
fn format_words_of_post() {
    let build = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(ToString::to_string).collect();
        format_left_line(&words)
    };
    assert_eq!(build(&[]), None);
    let one = "This post says “cheap”. Your brand leaves it out";
    assert_eq!(build(&["cheap"]).as_deref(), Some(one));
    let three = "This post says “cheap”, “best” and “free”. Your brand leaves them out";
    assert_eq!(build(&["cheap", "best", "free"]).as_deref(), Some(three));
}
