use super::*;

fn build_shop(launch_count: i64, ad_count: Option<i64>) -> ShopSummary {
    serde_json::from_value(serde_json::json!({
        "id": "1", "domain": "mill.example", "name": "Mill Lane", "currency": "GBP",
        "country": "GB", "product_count": 64, "updated_at": "2026-12-24T08:00:00Z",
        "launch_count": launch_count, "ranked_count": 0, "ad_count": ad_count,
        "niches": ["Coffee", "Cups", "Gift"], "top_products": [],
    }))
    .unwrap()
}

fn build_known() -> Vec<Country> {
    vec![Country {
        code: "GB".into(),
        name: "United Kingdom".into(),
    }]
}

#[test]
fn format_news_of_shop() {
    let read = |count| format_shop_news(&build_shop(count, None));
    assert_eq!(read(20).as_deref(), Some("20 new products in 30 days"));
    assert_eq!(read(1).as_deref(), Some("1 new product in 30 days"));
    assert_eq!(read(0).as_deref(), Some("64 products"));
}

#[test]
fn format_place_with_ads() {
    let read = |count| format_shop_place(&build_shop(0, count), &build_known());
    assert_eq!(
        read(Some(7)).as_deref(),
        Some("The United Kingdom, 7 ads in all countries")
    );
    assert_eq!(
        read(Some(0)).as_deref(),
        Some("The United Kingdom, no ad found yet")
    );
    assert_eq!(read(None).as_deref(), Some("The United Kingdom"));
}

#[test]
fn format_wishes_of_person() {
    let result = WishResult {
        followed: vec!["Mill Lane".into()],
        waiting: vec!["newshop.example".into()],
    };
    assert!(has_wishes(&result));
    assert_eq!(
        format_wishes(&result),
        "kilat follows Mill Lane now. kilat reads newshop.example now, and then follows it. \
        This can take two minutes."
    );
}

#[test]
fn format_age_of_shop() {
    assert_eq!(format_shop_age(12), "Open 12 days or more");
    assert_eq!(format_shop_age(65), "Open 2 mo or more");
    assert_eq!(format_shop_age(365), "Open 1 yr or more");
    assert_eq!(format_shop_age(880), "Open 2 yr 5 mo or more");
}

#[test]
fn add_country_of_shop() {
    let mut known = build_known();
    known.push(Country {
        code: "US".into(),
        name: "United States".into(),
    });
    let shop = build_shop(0, None);
    let read = |chosen: &[Country]| {
        let countries = list_look_countries(&shop, (chosen, &known));
        let codes = countries.into_iter().map(|country| country.code);
        codes.collect::<Vec<_>>().join(",")
    };
    assert_eq!(read(&known[1..]), "GB,US");
    assert_eq!(read(&known[..1]), "GB");
    assert_eq!(read(&[]), "GB");
}
