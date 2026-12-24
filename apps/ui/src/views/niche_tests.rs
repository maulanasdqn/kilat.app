use super::*;

#[test]
fn builds_safe_paths() {
    let (ads, shops) = build_niche_paths("Bath & Body");
    assert!(ads.starts_with("/ads?niche=Bath%20%26%20Body&"));
    assert!(shops.starts_with("/shops?niche=Bath%20%26%20Body&"));
}
