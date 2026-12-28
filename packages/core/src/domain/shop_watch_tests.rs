use chrono::Utc;
use uuid::Uuid;

use super::{build_shop_watch, SHOP_AD_COUNTRY};
use crate::domain::shop::{Shop, ShopDraft};
use crate::domain::source_search::SearchTopic;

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
    let watch = build_shop_watch(&build_shop(" Tentree ", Some("ca")));
    let topics = watch
        .expect("a named shop must give a watch")
        .list_follow_topics();
    assert_eq!(topics, vec![SearchTopic::build_for_name("Tentree", "CA")]);
}

#[test]
fn build_default_country() {
    let watch = build_shop_watch(&build_shop("Tentree", Some("zz")));
    let watch = watch.expect("a named shop must give a watch");
    assert_eq!(watch.countries, vec![SHOP_AD_COUNTRY.to_string()]);
    assert!(watch.list_product_topics().is_empty());
}

#[test]
fn find_no_watch() {
    assert!(build_shop_watch(&build_shop("tentree.com", None)).is_none());
    assert!(build_shop_watch(&build_shop("www.tentree.com", None)).is_none());
    assert!(build_shop_watch(&build_shop(" ", None)).is_none());
}
