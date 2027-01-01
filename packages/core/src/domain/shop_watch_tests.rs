use chrono::Utc;
use uuid::Uuid;

use super::{build_shop_watch, remove_shop_follows, SHOP_AD_COUNTRY};
use crate::domain::daily_search::WatchedBrand;
use crate::domain::meta_page::{ShopPage, META_PAGE_SOURCE};
use crate::domain::shop::{Shop, ShopDraft};
use crate::domain::source_search::SearchTopic;
use crate::domain::tiktok_profile::TIKTOK_SOURCE;

fn build_shop(name: &str, country: Option<&str>) -> Shop {
    Shop {
        id: Uuid::new_v4(),
        tenant_id: Uuid::new_v4(),
        details: ShopDraft {
            source: "shopify".into(),
            domain: "www.tentree.com".into(),
            name: name.into(),
            currency: "USD".into(),
            country: country.map(str::to_string),
            description: None,
            product_count: None,
            ship_country_count: None,
            niches: Vec::new(),
            opened_at: None,
            stack: None,
        },
        is_tracked: true,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

#[test]
fn build_named_watch() {
    let watch = build_shop_watch(&build_shop(" Tentree ", Some("ca")), &ShopPage::default());
    let topics = watch
        .expect("a named shop must give a watch")
        .list_follow_topics();
    assert_eq!(topics, vec![SearchTopic::build_for_name("Tentree", "CA")]);
}

#[test]
fn build_default_country() {
    let watch = build_shop_watch(&build_shop("Tentree", Some("zz")), &ShopPage::default());
    let watch = watch.expect("a named shop must give a watch");
    assert_eq!(watch.countries, vec![SHOP_AD_COUNTRY.to_string()]);
    assert!(watch.list_product_topics().is_empty());
}

#[test]
fn find_no_watch() {
    assert!(build_shop_watch(&build_shop("tentree.com", None), &ShopPage::default()).is_none());
    assert!(build_shop_watch(&build_shop("www.tentree.com", None), &ShopPage::default()).is_none());
    assert!(build_shop_watch(&build_shop(" ", None), &ShopPage::default()).is_none());
}

#[test]
fn remove_covered_follows() {
    let mut brands = vec![WatchedBrand {
        countries: vec!["ID".into()],
        follows: vec![" TENTREE ".into(), "Larisko Store".into()],
        ..WatchedBrand::default()
    }];
    remove_shop_follows(&mut brands, &["Tentree".to_string()]);
    assert_eq!(brands[0].follows, vec!["Larisko Store".to_string()]);
}

#[test]
fn build_page_watch() {
    let page = ShopPage {
        handle: Some("tentree".into()),
        page_id: Some("123456".into()),
        tiktok_handle: Some("tentree".into()),
    };
    let watch = build_shop_watch(&build_shop("tentree.com", Some("CA")), &page);
    let watch = watch.expect("a known page must give a watch");
    assert!(watch.follows.is_empty());
    assert_eq!(watch.topics[0].source, META_PAGE_SOURCE);
    assert_eq!(watch.topics[0].country, "CA");
    assert_eq!(watch.topics[1].source, TIKTOK_SOURCE);
}
