use serde_json::json;
use serde_json::Value;

use super::*;

fn build_post(id: &str, (date, day): (&str, &str)) -> Value {
    json!({
        "id": id, "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6,
        "plan": { "places": ["instagram"] }, "is_due": false,
        "plan_time": { "date": date, "day": day, "time": "18:00", "zone_name": "New York" },
    })
}

fn build_week(days: &[Vec<Value>], posted: usize) -> PostWeek {
    let row = json!({ "place": "instagram", "day": "Today", "time": null, "posted_at": "",
        "post": build_post("out", ("2026-12-25", "today")) });
    let days = days.iter().enumerate().map(|(place, planned)| {
        let posted = if place == 0 { posted } else { 0 };
        json!({ "date": "2026-12-25", "weekday": "Friday", "planned": planned,
            "posted": vec![row.clone(); posted] })
    });
    let week = json!({ "today": "2026-12-25", "time_zone": "America/New_York",
        "zone_name": "New York", "due": [], "days": days.collect::<Vec<Value>>(),
        "last_places": [], "is_first": false, "can_remind": true });
    serde_json::from_value(week).expect("The week is not valid.")
}

#[test]
fn find_first_free_post() {
    let first = build_post("p1", ("2026-12-26", "tomorrow"));
    let last = build_post("p2", ("2026-12-28", "Monday"));
    let week = build_week(&[Vec::new(), vec![first], vec![last]], 0);
    let post = find_next_post(&week, &[]).expect("The week has no post.");
    assert_eq!(post.id, "p1");
    let title = post.plan_time.as_ref().map(format_next_title);
    let line = "Your next post goes out tomorrow";
    assert_eq!(title.as_deref(), Some(line));
    let detail = format_next_detail(&post);
    assert_eq!(detail.as_deref(), Some("Instagram, 18:00"));
    let post = find_next_post(&week, &["p1".to_string()]);
    let title = post.and_then(|post| post.plan_time.as_ref().map(format_next_title));
    let line = "Your next post goes out on Monday";
    assert_eq!(title.as_deref(), Some(line));
}

#[test]
fn format_small_week() {
    let one = || build_post("p1", ("2026-12-26", "tomorrow"));
    let week = build_week(&[vec![one()]], 0);
    let line = "This is the only post of your week. kilat has 4 more ideas for you";
    assert_eq!(format_more_ideas(&week, 4), line);
    let week = build_week(&[vec![one(), one()]], 0);
    let line = "You have 2 posts this week. kilat has 1 more idea for you";
    assert_eq!(format_more_ideas(&week, 1), line);
    let week = build_week(&[vec![one()]], 1);
    let line = "You have 1 more post this week. kilat has 1 more idea for you";
    assert_eq!(format_more_ideas(&week, 1), line);
}

#[test]
fn format_empty_week() {
    let week = build_week(&[Vec::new()], 0);
    assert_eq!(count_planned(&week), 0);
    assert_eq!(format_empty_title(&week), "Nothing goes out this week");
    let week = build_week(&[Vec::new()], 1);
    let line = "Nothing more goes out this week";
    assert_eq!(format_empty_title(&week), line);
}
