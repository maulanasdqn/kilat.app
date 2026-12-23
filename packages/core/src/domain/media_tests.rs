use super::*;

#[test]
fn image_key_is_stable_and_public() {
    let key = build_image_key("https://cdn.example.com/a.jpg");
    assert_eq!(key, build_image_key("https://cdn.example.com/a.jpg"));
    assert_ne!(key, build_image_key("https://cdn.example.com/b.jpg"));
    assert!(is_public_key(&key));
}

#[test]
fn other_keys_are_not_public() {
    assert!(!is_public_key("videos/abc.mp4"));
    assert!(!is_public_key("images/../secrets"));
    assert!(!is_public_key("images/abc"));
}
