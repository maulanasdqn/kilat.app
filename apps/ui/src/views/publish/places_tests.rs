use serde_json::json;
use serde_json::Value;

use super::*;

fn build_post(plan: &Value, posted: &Value) -> Post {
    let post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6, "plan": plan, "posted": posted,
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

#[test]
fn use_places_of_post() {
    let last = [PostPlace::X];
    let posted = json!([
        { "place": "linkedin", "posted_at": "2026-12-18T10:00:00Z" },
        { "place": "instagram", "posted_at": "2026-12-18T11:00:00Z" },
        { "place": "instagram", "posted_at": "2026-09-01T10:00:00Z" },
    ]);
    let post = build_post(&Value::Null, &posted);
    let found = find_first_places(&post, &last);
    assert_eq!(found, [PostPlace::Instagram, PostPlace::Linkedin]);
    let post = build_post(&json!({ "places": ["tiktok"] }), &posted);
    assert_eq!(find_first_places(&post, &last), [PostPlace::Tiktok]);
}

#[test]
fn use_last_places() {
    let post = build_post(&Value::Null, &json!([]));
    assert_eq!(find_first_places(&post, &[PostPlace::X]), [PostPlace::X]);
    assert_eq!(find_first_places(&post, &[]), [PostPlace::Instagram]);
}

#[test]
fn format_detail_of_blog() {
    let post = build_post(&Value::Null, &json!([]));
    let mut site = BlogSite {
        is_open: true,
        ..BlogSite::default()
    };
    let find = |place, site: &BlogSite| find_auto_detail(place, (&post, site));
    assert_eq!(find(PostPlace::Wordpress, &site), Some(MISSING_LOGIN));
    assert_eq!(find(PostPlace::X, &site), None);
    site.name = Some("northbeam.example".to_string());
    assert_eq!(find(PostPlace::Wordpress, &site), Some(AUTO));
    site.is_lost = true;
    assert_eq!(find(PostPlace::Wordpress, &site), Some(MISSING_LOGIN));
}
