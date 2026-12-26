use serde_json::json;
use serde_json::Value;

use super::*;

fn build_planned(day: &str, is_due: bool, auto_places: &Value) -> Value {
    json!({
        "id": day, "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6,
        "plan": { "places": ["wordpress", "instagram"], "auto_places": auto_places },
        "is_due": is_due,
        "plan_time": { "date": "2026-12-25", "day": day, "time": "18:00", "zone_name": "New York" },
    })
}

fn build_week(planned: &Value) -> PostWeek {
    let day =
        json!({ "date": "2026-12-25", "weekday": "Friday", "planned": planned, "posted": [] });
    let week = json!({
        "today": "2026-12-24", "time_zone": "America/New_York", "zone_name": "New York",
        "due": [], "last_places": [], "is_first": false, "can_remind": false, "days": [day],
    });
    serde_json::from_value(week).expect("The week is not valid.")
}

#[test]
fn format_next_reminder() {
    let hand = json!(["wordpress"]);
    let week = build_week(&json!([
        build_planned("today", true, &hand),
        build_planned("today", false, &json!(["wordpress", "instagram"])),
        build_planned("tomorrow", false, &hand),
    ]));
    let post = find_next_post(&week).expect("There is no post.");
    assert_eq!(post.id, "tomorrow");
    let text = format!("Your next post is tomorrow at 18:00. {ONLY_REMINDERS}");
    assert_eq!(format_first_text(Some(post)), text);
    assert_eq!(format_first_text(None), ONLY_REMINDERS);
    let title = format_message_title(&post.list_hand_places());
    assert_eq!(title, "Time to post on Instagram");
    assert_eq!(format_message_title(&[]), "Time to post on Instagram");
    let line = "Tomorrow at 18:00 on WordPress and Instagram";
    assert_eq!(format_plan_places(post), line);
}
