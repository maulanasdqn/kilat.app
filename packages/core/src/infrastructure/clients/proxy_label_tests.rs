use super::build_proxy_label;

#[test]
fn build_label_drops_password() {
    let label = build_proxy_label("socks5://home-abc:secret@parallax-proxy.parallax:1080");
    assert_eq!(label, "socks5://home-abc@parallax-proxy.parallax:1080");
    assert!(!label.contains("secret"));
}

#[test]
fn build_label_keeps_url() {
    let label = build_proxy_label("http://proxy.local:8080");
    assert_eq!(label, "http://proxy.local:8080/");
}

#[test]
fn build_label_hides_text() {
    assert_eq!(build_proxy_label("home:secret"), "hidden");
}
