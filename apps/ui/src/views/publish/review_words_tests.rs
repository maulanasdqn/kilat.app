use serde_json::json;
use serde_json::Value;

use super::*;

fn read_post(line: &str, plan: &Value) -> Post {
    let time =
        json!({ "date": "2026-12-25", "day": "Friday", "time": "09:00", "zone_name": "Berlin" });
    serde_json::from_value(json!({
        "id": line, "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": line, "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 1, "plan": plan,
        "plan_time": if plan.is_null() { Value::Null } else { time },
    }))
    .expect("The post is not valid.")
}

fn build_review() -> PostReview {
    serde_json::from_value(json!({
        "posts": [], "places": ["instagram"],
        "time": { "date": "2026-12-26", "day": "tomorrow", "time": "18:00", "zone_name": "Berlin" },
    }))
    .expect("The review is not valid.")
}

#[test]
fn build_plan_choice() {
    let review = build_review();
    let new = PlanChoice::build(&read_post("Fresh", &Value::Null), &review);
    assert_eq!(new.format_line(), "Instagram, tomorrow 18:00");
    let planned = read_post("Fresh", &json!({ "places": ["tiktok"] }));
    let choice = PlanChoice::build(&planned, &review);
    assert_eq!(choice.format_line(), "TikTok, Friday 09:00");
    let places = vec![PostPlace::Facebook];
    let same = choice.build_moved(places.clone(), ("2026-12-25".into(), "10:00".into()));
    assert_eq!(same.format_line(), "Facebook, Friday 10:00");
    let moved = choice.build_moved(places, ("2027-01-04".into(), "10:00".into()));
    assert_ne!(moved.time.day, "Friday");
    assert_eq!(moved.time.date, "2027-01-04");
}

#[test]
fn format_review_words() {
    let mut post = read_post("Fresh", &Value::Null);
    assert_eq!(format_check_line(&post), Some("No sentence needs a check"));
    post.price_ends_at = Some("2026-12-25T10:00:00Z".to_string());
    let line = format_check_line(&post);
    assert_eq!(line, Some("The price matches your shop today"));
    post.is_price_old = true;
    assert_eq!(format_check_line(&post), None);
}

#[test]
fn find_missing_picture() {
    let mut post = read_post("Fresh", &Value::Null);
    let places = [PostPlace::Facebook, PostPlace::Instagram];
    assert!(is_picture_open(&post, &places) && !is_picture_open(&post, &places[..1]));
    post.product.image_key = Some("cup.jpg".to_string());
    assert!(!is_picture_open(&post, &places));
}
