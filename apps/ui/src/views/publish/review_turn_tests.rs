use serde_json::json;

use super::*;

fn read_posts(ids: &[&str]) -> Vec<Post> {
    let build = |id: &&str| {
        serde_json::from_value(json!({
            "id": id, "state": "ready", "problem": null, "used_at": null,
            "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
                "image_url": null, "image_key": null },
            "words": { "first_line": id, "text": "", "last_line": "" },
            "claims": [], "changes_left": 10, "sentence_count": 1, "plan": null, "plan_time": null,
        }))
        .expect("The post is not valid.")
    };
    ids.iter().map(build).collect()
}

fn read_review(ids: &[&str]) -> PostReview {
    let time =
        json!({ "date": "2026-12-26", "day": "tomorrow", "time": "18:00", "zone_name": "Berlin" });
    let review = json!({ "posts": [], "places": ["instagram"], "time": time });
    let review = serde_json::from_value(review).expect("The review is not valid.");
    PostReview {
        posts: read_posts(ids),
        ..review
    }
}

#[test]
fn move_through_posts() {
    let mut turn = ReviewTurn::default();
    let posts = read_posts(&["a", "b", "c"]);
    let find = |turn: &ReviewTurn, posts: &[Post]| {
        let shown = turn.find_shown(posts).map(|post| post.id);
        (shown.unwrap_or_default(), turn.format_place(posts))
    };
    assert_eq!(find(&turn, &posts), ("a".into(), "Post 1 of 3".into()));
    turn.add_step("a".into(), &ReviewStep::Changed);
    assert_eq!(find(&turn, &posts), ("b".into(), "Post 1 of 3".into()));
    assert_eq!(turn.find_last(posts.get(1)), Some(LastStep::Changed));
    assert_eq!(turn.find_last(posts.first()), None);
    turn.add_step("b".into(), &ReviewStep::Later);
    assert_eq!(find(&turn, &posts), ("c".into(), "Post 2 of 3".into()));
    let next = read_review(&["a", "b"]);
    let line = "Instagram, tomorrow 18:00".to_string();
    turn.add_step("c".into(), &ReviewStep::Planned(next.clone(), line));
    let next = next.posts;
    assert_eq!(find(&turn, &next), ("a".into(), "Post 3 of 3".into()));
    turn.delete_last();
    assert_eq!(find(&turn, &posts), ("c".into(), "Post 2 of 3".into()));
    turn.add_step("c".into(), &ReviewStep::Deleted);
    assert_eq!(find(&turn, &next), ("a".into(), "Post 2 of 2".into()));
    turn.add_step("a".into(), &ReviewStep::Later);
    assert_eq!(turn.find_shown(&next), None);
}

#[test]
fn format_review_counts() {
    let end = |planned, must_get_yes| ReviewEnd {
        planned,
        must_get_yes,
        ..ReviewEnd::default()
    };
    assert_eq!(format_review_end(end(0, false)), "No post is planned yet");
    assert_eq!(format_review_end(end(3, false)), "3 posts are planned");
    assert_eq!(format_review_end(end(1, true)), "Your post waits for a yes");
    assert_eq!(format_review_end(end(2, true)), "2 posts wait for a yes");
    assert_eq!(format_review_end(end(0, true)), "No post is planned yet");
    let done = ReviewEnd {
        has_week_plans: true,
        ..ReviewEnd::default()
    };
    assert_eq!(format_review_end(done), "All your posts are planned");
    let later = ReviewEnd { open: 1, ..done };
    assert_eq!(format_review_end(later), "No post is planned yet");
    assert_eq!(format_open_count(0), None);
    let line = format_open_count(1);
    assert_eq!(line.as_deref(), Some("1 post still has no plan"));
    let line = format_ready_line(2);
    assert_eq!(line, Some(("2 posts are ready".to_string(), "Plan them")));
}
