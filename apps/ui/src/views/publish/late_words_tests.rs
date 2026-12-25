use serde_json::json;

use super::*;

fn build_late(id: &str, (day, is_late): (&str, bool)) -> Post {
    let post = json!({
        "id": id, "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6,
        "plan": { "places": ["instagram"] }, "is_due": true, "is_late": is_late,
        "plan_time": { "date": "2026-12-05", "day": day, "time": "18:00", "zone_name": "New York" },
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

#[test]
fn join_two_late_posts() {
    let first = build_late("p1", ("December 5", true));
    let last = build_late("p2", ("December 8", true));
    let new = build_late("p3", ("today", false));
    let posts = vec![first.clone(), last.clone(), new.clone()];
    let (late, others) = split_late(posts);
    assert_eq!(late, [first.clone(), last]);
    assert_eq!(others, std::slice::from_ref(&new));
    let words = "Planned for December 5 to December 8";
    assert_eq!(format_old_days(&late), words);
    assert_eq!(format_old_days(&late[..1]), "Planned for December 5");
    let one = vec![first, new];
    assert_eq!(split_late(one.clone()), (Vec::new(), one));
}

#[test]
fn format_new_day() {
    let post = build_late("p1", ("December 5", true));
    let time = PlanTime {
        day: "tomorrow".to_string(),
        ..post.plan_time.clone().expect("The post has no plan.")
    };
    assert_eq!(format_new_time(&time), "Tomorrow, 18:00");
    let row = LatePost { post, time };
    assert_eq!(format_old_plan(&row), "Instagram, was December 5");
    let rows = [row];
    let found = find_new_time(&rows, "p1").map(|time| time.day);
    assert_eq!(found.as_deref(), Some("tomorrow"));
    assert_eq!(find_new_time(&rows, "p2"), None);
    let labels = [1, 2, 4].map(format_plan_again);
    let wanted = ["Plan it again", "Plan both again", "Plan all 4 again"];
    assert_eq!(labels, wanted);
    assert_eq!(format_new_title(4).0, "New days for 4 posts");
}
