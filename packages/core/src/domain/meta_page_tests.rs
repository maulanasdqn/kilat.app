use super::{
    build_page_topics, find_facebook_handle, ShopPage, FACEBOOK_PAGE_SOURCE, META_PAGE_SOURCE,
};
use crate::domain::site_socials::SocialLink;

fn build_links(url: &str) -> Vec<SocialLink> {
    vec![
        SocialLink {
            network: "Instagram".into(),
            url: "https://instagram.com/olipop".into(),
        },
        SocialLink {
            network: "Facebook".into(),
            url: url.into(),
        },
    ]
}

#[test]
fn find_page_handle() {
    let handle = find_facebook_handle(&build_links(
        "https://www.facebook.com/DrinkOlipop/?ref=bio",
    ));
    assert_eq!(handle.as_deref(), Some("drinkolipop"));
}

#[test]
fn find_no_handle() {
    assert_eq!(
        find_facebook_handle(&build_links("https://facebook.com/")),
        None
    );
    assert_eq!(
        find_facebook_handle(&build_links("https://facebook.com/profile.php?id=1")),
        None
    );
    assert_eq!(
        find_facebook_handle(&build_links("https://notfacebook.com/olipop")),
        None
    );
}

#[test]
fn build_page_search_first() {
    let page = ShopPage {
        handle: Some("drinkolipop".into()),
        page_id: Some("162352551085006".into()),
        tiktok_handle: None,
    };
    let topics = build_page_topics(&page, "US");
    assert_eq!(topics.len(), 1);
    assert_eq!(topics[0].source, META_PAGE_SOURCE);
    assert_eq!(topics[0].word, "162352551085006");
    assert_eq!(topics[0].country, "US");
}

#[test]
fn build_handle_search() {
    let page = ShopPage {
        handle: Some("drinkolipop".into()),
        ..ShopPage::default()
    };
    let topics = build_page_topics(&page, "US");
    assert_eq!(topics[0].source, FACEBOOK_PAGE_SOURCE);
    assert_eq!(topics[0].country, "");
    assert!(build_page_topics(&ShopPage::default(), "US").is_empty());
}
