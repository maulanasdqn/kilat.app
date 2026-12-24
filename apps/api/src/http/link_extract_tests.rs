use super::*;

#[test]
fn extract_scheme_and_host() {
    assert_eq!(
        extract_base_url("https://example.com/page"),
        "https://example.com"
    );
    assert_eq!(
        extract_base_url("http://localhost:3000/api"),
        "http://localhost:3000"
    );
}

#[test]
fn extract_links_from_html() {
    let html = r##"
        <a href="/about">About</a>
        <a href="/products">Products</a>
        <a href="https://other.com/page">External</a>
        <a href="#section">Anchor</a>
        <a href="/image.png">Image</a>
        <a href='/single-quotes'>Single</a>
    "##;
    let links = extract_links(html, "https://example.com", "https://example.com", 2);
    assert!(links.contains(&"https://example.com/about".to_string()));
    assert!(links.contains(&"https://example.com/products".to_string()));
    assert!(links.contains(&"https://example.com/single-quotes".to_string()));
    assert!(!links.iter().any(|l| l.contains("other.com")));
    assert!(!links.iter().any(|l| std::path::Path::new(l)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))));
}

#[test]
fn extract_nothing_without_depth() {
    let html = r#"<a href="/page">Page</a>"#;
    let links = extract_links(html, "https://example.com", "https://example.com", 0);
    assert_eq!(links.len(), 0);
}

#[test]
fn remove_duplicate_links() {
    let html = r#"
        <a href="/about">About</a>
        <a href="/about">About again</a>
        <a href="/about/">Trailing slash</a>
    "#;
    let links = extract_links(html, "https://example.com", "https://example.com", 2);
    let about_count = links.iter().filter(|l| l.contains("about")).count();
    assert_eq!(about_count, 1);
}
