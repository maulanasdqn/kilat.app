use super::*;

#[test]
fn landing_domain_drops_scheme_www_and_path() {
    let domain = build_landing_domain("https://WWW.Glow.com/products/a?x=1");
    assert_eq!(domain.as_deref(), Some("glow.com"));
}

#[test]
fn landing_domain_drops_the_port() {
    assert_eq!(
        build_landing_domain("http://shop.id:8080").as_deref(),
        Some("shop.id")
    );
}

#[test]
fn landing_domain_needs_a_web_url() {
    assert_eq!(build_landing_domain("ftp://glow.com"), None);
    assert_eq!(build_landing_domain("https://localhost/a"), None);
}

#[test]
fn media_filter_splits_video_and_image() {
    assert!(is_media_match(AdMedia::Video, true));
    assert!(!is_media_match(AdMedia::Image, true));
    assert!(is_media_match(AdMedia::All, false));
}
