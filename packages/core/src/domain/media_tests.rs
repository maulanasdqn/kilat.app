use super::*;

#[test]
fn build_stable_public_key() {
    let key = build_image_key("https://cdn.example.com/a.jpg");
    assert_eq!(key, build_image_key("https://cdn.example.com/a.jpg"));
    assert_ne!(key, build_image_key("https://cdn.example.com/b.jpg"));
    assert!(is_public_key(&key));
    assert_eq!(PictureSize::Small.build_key("images/abc"), "small/abc");
    assert!(!is_public_key(&PictureSize::Small.build_key(&key)));
}

#[test]
fn reject_other_key_paths() {
    assert!(!is_public_key("videos/abc.mp4"));
    assert!(!is_public_key("images/../secrets"));
    assert!(!is_public_key("images/abc"));
}
