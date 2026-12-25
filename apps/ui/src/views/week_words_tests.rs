use super::*;

fn build_row(state: NewsState, ad: Option<serde_json::Value>) -> BrandNews {
    BrandNews {
        brand: "Mill Lane".to_string(),
        state,
        ad_count: 3,
        live_count: 0,
        ad: ad.map(|ad| serde_json::from_value(ad).expect("The ad is not valid.")),
    }
}

fn build_ad(days_since_seen: i64) -> serde_json::Value {
    serde_json::json!({
        "id": "a1", "source": "meta_ads", "source_url": "https://a.example/1",
        "title": "Coffee grinder", "days_running": 130, "days_since_seen": days_since_seen,
        "created_at": "2026-12-01T00:00:00Z",
    })
}

#[test]
fn show_new_ads() {
    let row = build_row(NewsState::New, Some(build_ad(0)));
    assert_eq!(format_news_title(&row), "Mill Lane started 3 ads");
    assert_eq!(format_news_detail(&row), "Newest: “Coffee grinder”");
}

#[test]
fn show_old_ads() {
    let row = build_row(NewsState::Quiet, Some(build_ad(0)));
    assert_eq!(format_open_title(&row, true), "Mill Lane keeps this ad");
    assert_eq!(format_open_title(&row, false), "Mill Lane has no new ads");
    assert_eq!(format_news_detail(&row), "“Coffee grinder”, day 131");
    let mut ad = build_ad(0);
    ad["days_running"] = serde_json::json!(4);
    let row = build_row(NewsState::Quiet, Some(ad));
    assert_eq!(format_open_title(&row, true), "Mill Lane has no new ads");
    let live = "They still pay for “Coffee grinder”, day 5";
    assert_eq!(format_news_detail(&row), live);
    let row = build_row(NewsState::Quiet, Some(build_ad(9)));
    let last = "The last ad that we saw: “Coffee grinder”";
    assert_eq!(format_news_detail(&row), last);
    let row = build_row(NewsState::Quiet, None);
    assert_eq!(format_news_detail(&row), "We found no ad from them yet");
}

#[test]
fn count_closed_ads() {
    let mut row = build_row(NewsState::Quiet, None);
    let none = "We found no ad from them yet";
    assert_eq!(format_open_detail(&row, false), none);
    row.live_count = 9;
    let line = "They still pay for 9 ads. A plan opens them";
    assert_eq!(format_open_detail(&row, false), line);
    row.live_count = 1;
    let line = "They still pay for 1 ad. A plan opens it";
    assert_eq!(format_open_detail(&row, false), line);
}

#[test]
fn show_failed_look() {
    let row = build_row(NewsState::Failed, Some(build_ad(9)));
    assert_eq!(format_news_title(&row), "We could not look for Mill Lane");
    let since = "2026-12-22T03:00:00Z".to_string();
    let text = format_failed(Some(&since)).unwrap_or_default();
    assert!(text.contains("since December 22, 2026"));
    assert_eq!(format_failed(None), None);
}

#[test]
fn hide_missing_time() {
    assert_eq!(format_look(None), "");
}

#[test]
fn count_product_ads() {
    let build = |total, name: Option<&str>| ProductsWeek {
        looked_at: None,
        product_type: name.map(String::from),
        total,
        items: Vec::new(),
    };
    let one = build(1, Some("Coffee beans"));
    assert_eq!(format_products_title(&one), "1 new ad for coffee beans");
    assert_eq!(
        format_products_title(&build(4, None)),
        "4 new ads for your brand"
    );
}
