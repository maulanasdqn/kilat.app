use serde_json::json;

use super::*;

fn build_post(more: &serde_json::Value) -> Post {
    let mut post = json!({
        "id": "0191d9a4-0000-7000-8000-000000000001", "language": "English", "state": "ready",
        "product": { "title": "House Blend" },
        "words": { "first_line": "Fresh Beans", "text": "Roasted on Monday.", "last_line": "" },
        "started_at": "2026-12-01T10:00:00Z", "created_at": "2026-12-01T10:00:00Z",
    });
    let fields = more.as_object().expect("The fields are not an object.");
    for (name, value) in fields {
        post[name] = value.clone();
    }
    serde_json::from_value(post).expect("The post is not valid.")
}

fn build_posted(rows: &[(&str, &str)]) -> serde_json::Value {
    let rows = rows.iter();
    rows.map(|(place, at)| json!({ "place": place, "posted_at": at }))
        .collect()
}

#[test]
fn find_group_of_post() {
    let plan =
        json!({ "places": ["x"], "goes_out_at": "2026-12-28T10:00:00Z", "time_zone": "UTC" });
    let posted = build_posted(&[("x", "2026-12-20T10:00:00Z")]);
    let find = |more| build_post(&more).find_group();
    assert_eq!(find(json!({})), PostGroup::Ready);
    assert_eq!(find(json!({ "state": "writing" })), PostGroup::Ready);
    assert_eq!(find(json!({ "posted": posted })), PostGroup::WentOut);
    let used = json!({ "used_at": "2026-12-20T10:00:00Z" });
    assert_eq!(find(used), PostGroup::WentOut);
    let again = json!({ "posted": posted, "plan": plan });
    assert_eq!(find(again), PostGroup::Planned);
}

#[test]
fn show_last_place_round() {
    let posted = build_posted(&[
        ("facebook", "2026-09-01T10:00:00Z"),
        ("tiktok", "2026-12-18T10:00:00Z"),
        ("instagram", "2026-12-18T11:00:00Z"),
    ]);
    let post = build_post(&json!({ "posted": posted }));
    let last = post.find_went_out().expect("The post did not go out.");
    assert_eq!(last.at.to_rfc3339(), "2026-12-18T11:00:00+00:00");
    assert_eq!(last.places, [PostPlace::Instagram, PostPlace::Tiktok]);
}

#[test]
fn find_words_and_product() {
    let post = build_post(&json!({}));
    let is_match = |text| PostSearch::parse(text).is_match(&post);
    assert!(is_match(""));
    assert!(is_match("monday BEANS"));
    assert!(is_match(" house "));
    assert!(!is_match("beans tuesday"));
}

#[test]
fn open_first_full_group() {
    let find = |failed, planned, went_out| {
        let counts = PostCounts {
            ready: 0,
            failed,
            planned,
            went_out,
        };
        counts.find_first_group()
    };
    assert_eq!(find(1, 1, 1), PostGroup::Ready);
    assert_eq!(find(0, 1, 1), PostGroup::WentOut);
    assert_eq!(find(0, 1, 0), PostGroup::Planned);
    assert_eq!(find(0, 0, 0), PostGroup::Ready);
}
