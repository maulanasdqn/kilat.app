use serde_json::json;
use serde_json::Value;

use super::*;

fn build_post(plan: &Value, round: &Value) -> Post {
    let post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6, "plan": plan, "round": round,
        "plan_time": { "date": "2026-12-25", "day": "today", "time": "18:00", "zone_name": "New York" },
        "is_due": true,
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

fn build_turn(place: &str, day: &str) -> Value {
    json!({ "place": place, "posted_at": "2026-12-25T15:00:00.123456Z", "is_auto": place == "wordpress",
        "link": null, "turn": format!("{place}-1"), "local": { "date": "2026-12-25", "day": day, "time": "10:00", "zone_name": "New York" } })
}

#[test]
fn format_next_channel() {
    let plan = json!({ "places": ["instagram", "facebook"] });
    let first = build_post(&plan, &json!([]));
    let title = format_turn_title(&first, PostPlace::Instagram);
    assert_eq!(title, "Time to post on Instagram");
    assert!(format_turn_line(&first).starts_with("Planned: Today at"));
    let turns = json!([
        build_turn("wordpress", "today"),
        build_turn("instagram", "today")
    ]);
    let next = build_post(&json!({ "places": ["facebook"] }), &turns);
    let title = format_turn_title(&next, PostPlace::Facebook);
    assert_eq!(title, "Now post on Facebook");
    assert_eq!(format_turn_line(&next), "1 of 2 is done");
}

#[test]
fn format_day_of_channel() {
    let days = ["today", "December 20"];
    let turns = json!([
        build_turn("wordpress", days[0]),
        build_turn("instagram", days[1])
    ]);
    let post = build_post(&Value::Null, &turns);
    let lines: Vec<String> = post.round.iter().map(format_turn_day).collect();
    let words = ["kilat posted it today", "You posted it on December 20"];
    assert_eq!(lines, words);
    assert_eq!(format_out_line(&post, true), IN_WEEK);
    let can_add: Vec<bool> = post.round.iter().map(can_add_numbers).collect();
    assert_eq!(can_add, [false, true]);
    let post = build_post(&Value::Null, &json!([build_turn("instagram", "today")]));
    let question = "Tomorrow we ask you how it did";
    assert_eq!(format_out_line(&post, true), question);
    assert_eq!(format_out_line(&post, false), IN_WEEK);
}

#[test]
fn format_week_of_waiting() {
    assert_eq!(format_quiet_week(0), "No post goes out this week");
    assert_eq!(format_quiet_week(1), "No post goes out");
}

#[test]
fn format_answer_of_day() {
    let open = build_post(&json!({ "places": ["facebook"] }), &json!([]));
    let words = format_saved_day(&open, PostPlace::Facebook);
    assert_eq!(words, "Facebook is in your plan again");
    let words = format_saved_day(&open, PostPlace::Instagram);
    assert_eq!(words, "The day is saved");
}
