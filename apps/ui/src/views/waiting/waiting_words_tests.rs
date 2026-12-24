use serde_json::json;

use super::*;

fn build_row(task: &str, (first_line, claims): (&str, usize)) -> WaitingPost {
    let claim = json!({ "sentence": "Ours do.", "true_sentence": null });
    serde_json::from_value(json!({
        "task": task,
        "post": {
            "id": "p1", "state": "ready", "problem": null, "used_at": null,
            "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
                "image_url": null, "image_key": null },
            "words": { "first_line": first_line, "text": "", "last_line": "" },
            "claims": vec![claim; claims], "changes_left": 10, "sentence_count": 6,
            "plan": { "places": ["instagram", "tiktok"] }, "is_due": false,
            "plan_time": { "date": "2026-12-25", "day": "Friday", "time": "18:00", "zone_name": "New York" },
        }
    }))
    .expect("The post is not valid.")
}

fn build_title(row: WaitingPost) -> (String, String) {
    let item = list_waiting_items(&[row]).remove(0);
    (item.title, item.label)
}

#[test]
fn format_post_in_item() {
    let build = |task, line, claims| build_title(build_row(task, (line, claims)));
    let (title, label) = build("send", "Fresh beans.", 0);
    assert_eq!(title, "It is time to post “Fresh beans”");
    assert_eq!(label, "Post it from this phone");
    assert_eq!(
        build("today", "Fresh beans", 0).0,
        "Post “Fresh beans” at 18:00"
    );
    let (title, label) = build("check", "Fresh beans", 2);
    assert_eq!(title, "“Fresh beans” cannot go out yet");
    assert_eq!(label, "Check 2 sentences");
    let blocked = list_waiting_items(&[build_row("check", ("Fresh beans", 1))]);
    assert_eq!(
        blocked[0].detail,
        "One sentence needs you. Planned for Friday at 18:00"
    );
    assert_eq!(build("write", "", 0).0, "“House Blend” has no words yet");
}

#[test]
fn join_ready_posts() {
    let ready = |line| build_row("plan", (line, 0));
    let one = list_waiting_items(&[ready("Fresh beans")]);
    assert_eq!(one[0].title, "“Fresh beans” is ready");
    let rows = [
        build_row("send", ("Due", 0)),
        ready("Fresh beans"),
        ready("Beans of today"),
        ready("Gift box"),
    ];
    let items = list_waiting_items(&rows);
    assert_eq!(items.len(), 2);
    assert_eq!(items[1].title, "“Fresh beans” and 2 more posts are ready");
    assert_eq!(items[1].label, "Plan them");
    assert_eq!(format_waiting_title(items.len()), "2 things need you");
}

#[test]
fn split_long_name() {
    let line = "Your coffee was roasted on Monday, and it is in your cup on Thursday";
    let row = build_row("plan", (line, 0));
    let name = format_post_name(&row.post);
    assert_eq!(name, "“Your coffee was roasted on Monday, and it is in…”");
    let row = build_row("plan", (&"ü".repeat(60), 0));
    assert_eq!(format_post_name(&row.post).chars().count(), 51);
}
