use super::*;

#[test]
fn use_text_that_shows() {
    let dark = format_mark_style(Some("#5b3418"));
    assert_eq!(
        dark.as_deref(),
        Some("background-color: #5b3418; color: #ffffff")
    );
    let light = format_mark_style(Some("#f2c230"));
    assert_eq!(
        light.as_deref(),
        Some("background-color: #f2c230; color: #141414")
    );
}

#[test]
fn accept_only_full_colors() {
    for color in ["red", "#fff", "#12345g", "#1f6f54; top: 0", ""] {
        assert_eq!(format_mark_style(Some(color)), None, "{color}");
    }
    assert_eq!(format_mark_style(None), None);
}

#[test]
fn build_letter_of_name() {
    assert_eq!(find_first_letter(" tally Jar"), "T");
    assert_eq!(find_first_letter(""), "K");
}
