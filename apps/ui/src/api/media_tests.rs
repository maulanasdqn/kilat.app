use super::*;

#[test]
fn find_source_prefers_stored() {
    let source = find_image_source(Some("images/abc"), Some("https://cdn.test/a.jpg"));
    assert_eq!(source.as_deref(), Some("/api/v1/media/images/abc"));
}

#[test]
fn find_source_keeps_link() {
    let source = find_image_source(Some(""), Some("https://cdn.test/a.jpg"));
    assert_eq!(source.as_deref(), Some("https://cdn.test/a.jpg"));
    assert_eq!(find_image_source(None, None), None);
}
