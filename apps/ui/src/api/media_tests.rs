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

#[test]
fn build_small_sources() {
    let build = |source: &str| build_small_source(source.to_string());
    assert_eq!(
        build("/api/v1/media/images/abc"),
        "/api/v1/media/images/abc?size=small"
    );
    assert_eq!(
        build("https://cdn.shopify.com/s/a.jpg?v=1"),
        "https://cdn.shopify.com/s/a.jpg?v=1&width=640"
    );
    let sized = "https://cdn.shopify.com/s/a.jpg?width=300";
    assert_eq!(build(sized), sized);
    assert_eq!(build("https://cdn.test/a.jpg"), "https://cdn.test/a.jpg");
}
