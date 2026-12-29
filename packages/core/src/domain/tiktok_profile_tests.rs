use super::{build_tiktok_topic, find_tiktok_handle, TIKTOK_SOURCE};
use crate::domain::site_socials::SocialLink;

fn build_links(url: &str) -> Vec<SocialLink> {
    vec![SocialLink {
        network: "TikTok".into(),
        url: url.into(),
    }]
}

#[test]
fn find_profile_handle() {
    let handle = find_tiktok_handle(&build_links("https://www.tiktok.com/@DrinkOlipop?lang=en"));
    assert_eq!(handle.as_deref(), Some("drinkolipop"));
    let plain = find_tiktok_handle(&build_links("http://tiktok.com/@ritual"));
    assert_eq!(plain.as_deref(), Some("ritual"));
}

#[test]
fn find_no_handle() {
    assert_eq!(
        find_tiktok_handle(&build_links("https://www.tiktok.com/")),
        None
    );
    assert_eq!(
        find_tiktok_handle(&build_links("https://www.tiktok.com/tag/olipop")),
        None
    );
    assert_eq!(
        find_tiktok_handle(&build_links("https://nottiktok.com/@olipop")),
        None
    );
}

#[test]
fn build_profile_topic() {
    let topic = build_tiktok_topic("drinkolipop").expect("a handle must give a topic");
    assert_eq!(topic.source, TIKTOK_SOURCE);
    assert_eq!(topic.word, "drinkolipop");
    assert!(build_tiktok_topic("bad handle").is_none());
}
