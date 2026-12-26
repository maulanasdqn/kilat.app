use serde_json::json;

use super::*;

fn build_list(states: &[&str]) -> PostList {
    let build = |state: &&str| {
        json!({
            "id": "p1", "state": state, "problem": null, "used_at": null,
            "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
                "image_url": null, "image_key": null },
            "words": { "first_line": "Fresh", "text": "", "last_line": "" },
            "claims": [], "changes_left": 10, "sentence_count": 6, "went_out": null,
        })
    };
    let posts: Vec<_> = states.iter().map(build).collect();
    serde_json::from_value(json!({
        "group": "all", "counts": { "ready": 1, "planned": 0, "went_out": 0 },
        "has_more": false, "posts": posts,
    }))
    .expect("The list is not valid.")
}

#[test]
fn find_post_in_work() {
    assert!(build_list(&["ready", "writing"]).is_writing());
    assert!(!build_list(&["ready", "failed"]).is_writing());
    assert!(!build_list(&[]).is_writing());
}

#[test]
fn find_carousel_in_work() {
    let mut list = build_list(&["ready"]);
    let carousel = json!({
        "state": "writing", "problem": null, "cards": [],
        "colors": [], "is_used": true, "updated_at": "2026-12-26T01:00:00Z",
    });
    let carousel = serde_json::from_value(carousel).expect("The carousel is not valid.");
    list.posts[0].post.carousel = Some(carousel);
    assert!(list.is_writing());
}
