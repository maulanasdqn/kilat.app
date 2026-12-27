use serde_json::json;

use super::*;

#[test]
fn find_best_gain() {
    let row = |turn: &str, views: i64| {
        json!({ "post_id": "a", "turn": turn, "title": "Your grinder", "image_key": null,
            "image_url": null, "place": "instagram", "link": null, "day": "December 14",
            "is_today": false, "numbers": { "views": views, "likes": 1, "comments": null, "shares": null },
            "rate": null, "usual": { "views": 1_000, "likes": null, "comments": null, "shares": null, "rate": null },
            "saved_time": null })
    };
    let sum = json!({ "count": null, "change": null, "post_count": 0 });
    let page = json!({ "days": 90, "has_posts": true, "count": 2, "has_more": false,
        "sums": { "views": sum, "likes": sum, "comments": sum, "shares": sum },
        "rows": [row("1", 900), row("2", 3_050)] });
    let page: ResultPage = serde_json::from_value(page).unwrap();
    let gain = find_gain(&page, "a");
    assert_eq!(gain.as_deref(), Some("3 times your usual views"));
    assert_eq!(find_gain(&page, "b"), None);
}

#[test]
fn format_credit_need() {
    let build = |left: i64| -> Allowance {
        let credits = json!({ "post": 74, "carousel": 74, "left": left });
        let row =
            json!({ "posts_left": 1, "monthly_posts": 9, "opens_on": "", "credits": credits });
        serde_json::from_value(row).unwrap()
    };
    let need = format_need(Some(&build(100)));
    assert_eq!(
        need.as_deref(),
        Some("A carousel needs 148 credits. You have 100")
    );
    assert_eq!(format_need(Some(&build(148))), None);
    assert_eq!(format_need(None), None);
}
