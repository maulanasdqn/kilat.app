use super::*;

#[test]
fn stored_image_comes_first() {
    let source = find_image_source(Some("images/abc"), Some("https://cdn.test/a.jpg"));
    assert_eq!(source.as_deref(), Some("/api/v1/media/images/abc"));
}

#[test]
fn failed_copy_keeps_the_source_link() {
    let source = find_image_source(Some(""), Some("https://cdn.test/a.jpg"));
    assert_eq!(source.as_deref(), Some("https://cdn.test/a.jpg"));
    assert_eq!(find_image_source(None, None), None);
}
