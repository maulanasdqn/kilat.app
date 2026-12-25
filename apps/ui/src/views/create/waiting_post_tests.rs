use super::*;

#[test]
fn format_wait_state() {
    let mut post: Post = serde_json::from_value(serde_json::json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6,
    }))
    .expect("The post is not valid.");
    assert_eq!(find_wait_line(&post, true), None);
    post.plan = serde_json::from_value(serde_json::json!({
        "places": ["instagram"], "post_at": "2027-01-05T09:00:00Z", "time_zone": "Europe/Berlin",
    }))
    .ok();
    assert!(post.plan.is_some());
    assert_eq!(find_wait_line(&post, false), None);
    assert_eq!(format_state_line(&post, true), WAIT_LINE);
}
