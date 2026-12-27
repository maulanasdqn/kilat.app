use serde_json::json;

use super::*;
use crate::api::send_types::SendProblem;

fn build_row(task: &str, (first_line, claims): (&str, usize)) -> WaitingPost {
    let claim = json!({ "sentence": "Ours do.", "true_sentence": null });
    serde_json::from_value(json!({
        "task": task,
        "name": format!("“{first_line}”"),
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
    let (title, label) = build("send", "Fresh beans", 0);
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
    assert_eq!(
        build("write", "House Blend", 0).0,
        "“House Blend” has no words yet"
    );
}

#[test]
fn join_asked_posts() {
    let ask = |line| build_row("yes", (line, 0));
    let (title, label) = build_title(ask("Fresh beans"));
    assert_eq!(title, "“Fresh beans” waits for your yes");
    assert_eq!(label, "Read the post");
    let items = list_waiting_items(&[ask("Fresh beans"), ask("Gift box")]);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].title, "2 posts wait for your yes");
    assert_eq!(items[0].label, "Read them");
    let (title, label) = build_title(build_row("missed", ("Fresh beans", 0)));
    assert_eq!(title, "“Fresh beans” got no yes in time");
    assert_eq!(label, "Choose a new day");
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
fn format_late_day() {
    let mut row = build_row("send", ("Fresh beans", 0));
    row.post.is_due = true;
    let late = list_waiting_items(&[row.clone()]).remove(0);
    assert_eq!(
        late.detail,
        "Planned for Friday. This one goes to Instagram and TikTok from your phone"
    );
    if let Some(time) = row.post.plan_time.as_mut() {
        time.day = "today".to_string();
    }
    let now = list_waiting_items(&[row.clone()]).remove(0);
    assert!(now.detail.starts_with("This one goes"));
    row.task = PostTask::Check;
    let item = list_waiting_items(&[row]).remove(0);
    assert!(item.detail.ends_with("The time was today at 18:00"));
}

#[test]
fn show_stopped_post() {
    let mut row = build_row("stopped", ("Fresh beans", 0));
    row.post.send.problem = Some(SendProblem::Login);
    let item = list_waiting_items(&[row]).remove(0);
    assert_eq!(item.title, "“Fresh beans” did not go out");
    assert_eq!(
        item.detail,
        "WordPress asks you to log in again. Your post is safe"
    );
    assert_eq!(item.label, "See what to do");
    assert!(item.has_problem);
}

#[test]
fn join_late_posts() {
    let mut late = build_row("send", ("Fresh beans", 0));
    late.post.send.is_late = true;
    let due = build_row("send", ("Beans of today", 0));
    let mut stopped = build_row("stopped", ("Gift box", 0));
    stopped.post.send.problem = Some(SendProblem::Login);
    let rows = [stopped, late.clone(), late.clone(), due.clone()];
    let items = list_waiting_items(&rows);
    let counts: Vec<usize> = items.iter().map(|item| item.late.len()).collect();
    assert_eq!(counts, [0, 2, 0]);
    let items = list_waiting_items(&[late, due]);
    assert_eq!(items[0].late.len(), 1);
    assert_eq!(items[0].label, "Post it from this phone");
}

#[test]
fn show_stock_of_product() {
    let rows = [
        build_row("today", ("Gift box", 0)),
        build_row("back", ("Slow mornings", 0)),
        build_row("sold_out", ("Fresh beans", 0)),
    ];
    let items = list_waiting_items(&rows);
    assert_eq!(items[0].title, "House Blend is sold out");
    assert_eq!(items[0].label, "See what you can do");
    assert_eq!(
        items[0].detail,
        "Nobody saw your post. Planned for Friday at 18:00"
    );
    assert_eq!(items[2].title, "House Blend is back");
    assert!(matches!(items[2].to, Route::Places { .. }));
}
