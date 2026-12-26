use serde_json::json;
use serde_json::Value;

use super::*;

const ROW: CarouselRow = CarouselRow {
    is_open: true,
    price: Some(74),
    left: 900,
    must_pay: false,
};

fn build_post(places: &Value, parts: &Value) -> Post {
    let mut post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6, "plan": { "places": places },
    });
    for (name, value) in parts.as_object().into_iter().flatten() {
        post[name] = value.clone();
    }
    serde_json::from_value(post).expect("The post is not valid.")
}

fn read_allowance(left: i64, stop: &Value) -> Allowance {
    let credits = json!({ "post": 9, "carousel": 74, "left": left, "can_pay": true, "stop": stop });
    let answer =
        json!({ "posts_left": 9, "monthly_posts": 9, "opens_on": "1 January", "credits": credits });
    serde_json::from_value(answer).expect("The answer is not valid.")
}

#[test]
fn list_other_places() {
    let post = build_post(&json!(["instagram", "x"]), &json!({}));
    let places = list_more_places(&post, false);
    assert_eq!(places.len(), PostPlace::ALL.len() - 3);
    assert!(!places.contains(&PostPlace::Instagram));
    assert!(list_more_places(&post, true).contains(&PostPlace::Wordpress));
}

#[test]
fn hide_page_without_more() {
    let all = json!([
        "instagram",
        "facebook",
        "tiktok",
        "linkedin",
        "x",
        "threads"
    ]);
    assert!(has_more_places(&build_post(&all, &json!({}))));
    let carousel = json!({ "carousel": { "state": "writing", "problem": null, "cards": [],
        "colors": [], "is_used": true, "updated_at": "2026-12-01T10:00:01Z" } });
    assert!(!has_more_places(&build_post(&all, &carousel)));
}

#[test]
fn select_first_places() {
    let open = [PostPlace::Facebook, PostPlace::X];
    let last = [PostPlace::Instagram, PostPlace::Facebook];
    let choice = MoreChoice::build_first((&open, &last), ROW);
    assert_eq!(choice.places, [PostPlace::Facebook]);
    assert!(choice.has_carousel);
    let row = CarouselRow {
        must_pay: true,
        ..ROW
    };
    assert!(!MoreChoice::build_first((&open, &last), row).has_carousel);
}

#[test]
fn format_one_sum() {
    let mut choice = MoreChoice::default();
    assert!(choice.is_empty());
    assert_eq!(choice.format_sum(ROW), None);
    assert_eq!(choice.format_label(ROW), "Choose a place");
    choice.places = vec![PostPlace::Facebook, PostPlace::X, PostPlace::Threads];
    let sum = choice.format_sum(ROW);
    assert_eq!(sum.as_deref(), Some("3 places, 0 credits more"));
    assert_eq!(choice.format_label(ROW), "Add 3 places");
    choice.has_carousel = true;
    let sum = choice.format_sum(ROW);
    let wanted = "3 places and 1 carousel, 74 credits more";
    assert_eq!(sum.as_deref(), Some(wanted));
    assert_eq!(choice.format_label(ROW), "Make a carousel and add 3 places");
    let row = CarouselRow { price: None, ..ROW };
    assert_eq!(choice.format_sum(row), None);
}

#[test]
fn format_row_price() {
    assert_eq!(format_row(SAME, None), "The same post");
    assert_eq!(format_row(SAME, Some(0)), "The same post, 0 credits");
}

#[test]
fn stop_with_few_credits() {
    let post = build_post(&json!(["x"]), &json!({}));
    let allowance = read_allowance(40, &Value::Null);
    let row = find_carousel_row(&post, (Some(&allowance), true));
    assert!(row.is_open && row.must_pay);
    let choice = MoreChoice {
        has_carousel: true,
        ..MoreChoice::default()
    };
    assert_eq!(choice.format_label(row), "Get more credits");
    assert_eq!(format_left(row).as_deref(), Some("You have 40 credits"));
    let allowance = read_allowance(900, &json!("email"));
    let row = find_carousel_row(&post, (Some(&allowance), true));
    assert!(!row.is_open);
}
