use super::*;

fn build_row(ad_count: i64, longest_days: Option<i64>) -> FollowedBrand {
    FollowedBrand {
        brand: "Harbor Roast".into(),
        shop_id: None,
        landing_domain: Some("harbor.example".into()),
        ad_count,
        longest_days,
        launch_count: None,
    }
}

#[test]
fn facts_name_the_ads_and_the_new_products() {
    assert_eq!(
        format_brand_facts(&build_row(12, Some(94))),
        "12 ads, the longest for 94 days"
    );
    let row = FollowedBrand {
        launch_count: Some(3),
        ..build_row(0, None)
    };
    assert_eq!(
        format_brand_facts(&row),
        "No ad found yet, 3 new products in 30 days"
    );
}

#[test]
fn address_needs_a_name_and_an_end() {
    let find = |text: &str| find_shop_address(text);
    assert_eq!(
        find(" https://Harbor.com/shop ").as_deref(),
        Some("harbor.com")
    );
    assert_eq!(find("harbor roast"), None);
    assert_eq!(find("harbor."), None);
    assert_eq!(find("dr. pine"), None);
}

#[test]
fn search_reads_words_in_any_order() {
    let row = build_row(1, None);
    assert!(has_brand_words(&row, "roast harbor"));
    assert!(has_brand_words(&row, "https://harbor.example/shop"));
    assert!(!has_brand_words(&row, "pine"));
}
