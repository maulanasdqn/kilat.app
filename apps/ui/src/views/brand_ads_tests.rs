use super::*;
use crate::api::brand_types::FitReason;

fn build_ad(id: &str) -> Ad {
    let row = serde_json::json!({
        "id": id, "source": "meta_ads", "source_url": "https://a.example", "title": id,
        "created_at": "2026-12-01T00:00:00Z",
    });
    serde_json::from_value(row).expect("The ad is not valid.")
}

#[test]
fn hide_repeated_ads() {
    let first = [FittingAd {
        ad: build_ad("a2"),
        reason: FitReason::Sells("Coffee beans".to_string()),
    }];
    let rest = filter_other_ads(vec![build_ad("a1"), build_ad("a2")], &first);
    let ids: Vec<&str> = rest.iter().map(|ad| ad.id.as_str()).collect();
    assert_eq!(ids, ["a1"]);
}
