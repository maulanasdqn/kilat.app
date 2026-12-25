use serde_json::json;
use serde_json::Value;

use super::*;

fn build_view(change: &Value) -> MoveView {
    let numbers = json!({ "drafts": 1_214, "files": 48, "planned_posts": 3, "credits": 1_240 });
    let mut view = json!({
        "before": numbers, "after": numbers, "undated_drafts": 0, "has_new_way": true,
        "has_bill": true, "next_post": null, "support_email": "help@example.com",
    });
    for (name, value) in change.as_object().expect("The change is not an object.") {
        view[name] = value.clone();
    }
    serde_json::from_value(view).expect("The numbers are not valid.")
}

#[test]
fn show_equal_numbers() {
    let view = build_view(&json!({}));
    let values: Vec<String> = list_move_rows(&view).into_iter().map(|row| row.1).collect();
    assert_eq!(
        values,
        ["1,214 of 1,214", "3 of 3, same times", "48 of 48", "1,240"]
    );
    assert_eq!(format_lost_work(&view), None);
    let link = build_mail_link(&view).expect("The link is missing.");
    assert!(link.starts_with("mailto:help@example.com?subject=Something%20is%20missing"));
    assert!(link.contains("Photos%20and%20clips%3A%2048%20of%2048"));
}

#[test]
fn show_lost_work() {
    let numbers = json!({ "drafts": 1_213, "files": 46, "planned_posts": 3, "credits": 1_240 });
    let view = build_view(&json!({ "after": numbers }));
    let line = "Not here yet: 1 draft, 2 photos and clips. We look for them in Zonehook";
    assert_eq!(format_lost_work(&view).as_deref(), Some(line));
    let numbers = json!({ "drafts": 1_214, "files": 47, "planned_posts": 3, "credits": 1_240 });
    let view = build_view(&json!({ "after": numbers }));
    let line = "Not here yet: 1 photo or clip. We look for it in Zonehook";
    assert_eq!(format_lost_work(&view).as_deref(), Some(line));
}

#[test]
fn show_undated_drafts() {
    assert_eq!(format_undated(0), None);
    let line = format_undated(4).expect("The line is missing.");
    assert_eq!(
        line,
        "4 drafts had a date and no approval. They have no date now"
    );
    let line = Some("Your drafts are in Your posts");
    assert_eq!(find_draft_link(214), line);
    let change = json!({ "undated_drafts": 1, "undated_draft": "one" });
    assert_eq!(find_undated(&build_view(&change)).as_deref(), Some("one"));
    let change = json!({ "undated_drafts": 2, "undated_draft": "one" });
    assert_eq!(find_undated(&build_view(&change)), None);
}

#[test]
fn hide_empty_rows() {
    let numbers = json!({ "credits": 500 });
    let view = build_view(&json!({ "before": numbers, "after": numbers }));
    assert_eq!(list_move_rows(&view), [("Credits", "500".to_string())]);
}
