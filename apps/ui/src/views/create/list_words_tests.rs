use serde_json::json;
use serde_json::Value;

use super::*;

fn build_row(went_out: &Value) -> PostRow {
    serde_json::from_value(json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Fresh", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6, "went_out": went_out,
    }))
    .expect("The row is not valid.")
}

fn build_out(day: &str, places: &Value) -> PostRow {
    build_row(&json!({ "at": format!("{day}T12:00:00Z"), "places": places }))
}

#[test]
fn build_path_of_list() {
    let path = build_group_path(("", " "), 1);
    assert_eq!(path, "/posts/groups?max=20");
    let path = build_group_path(("went_out", "fresh beans"), 3);
    assert_eq!(path, "/posts/groups?max=60&group=went_out&q=fresh%20beans");
    let wrong = build_group_path(("nothing", ""), 1);
    assert_eq!(wrong, "/posts/groups?max=20");
}

#[test]
fn format_line_of_row() {
    let line = |row: &PostRow| format_row_line(row, PostGroup::WentOut);
    let both = build_out("2020-12-18", &json!(["instagram", "tiktok"]));
    assert_eq!(line(&both), "December 18, 2020, Instagram and TikTok");
    assert_eq!(format_row_line(&both, PostGroup::Planned), "Ready to use");
    let empty_places = build_out("2020-12-18", &json!([]));
    assert_eq!(line(&empty_places), "December 18, 2020");
}

#[test]
fn format_line_of_top() {
    let build = |views: i64| {
        let top = json!({ "place": "instagram", "views": views });
        serde_json::from_value::<TopResult>(top).expect("The result is not valid.")
    };
    assert_eq!(format_top_line(&build(4_820)), "Instagram, 4,820 views");
    assert_eq!(format_top_line(&build(1)), "Instagram, 1 view");
}

#[test]
fn build_group_of_month() {
    let days = ["2020-12-18", "2020-12-02", "2020-11-27", "2019-11-27"];
    let rows: Vec<PostRow> = days.iter().map(|day| build_out(day, &json!([]))).collect();
    let months = build_months(rows.clone(), PostGroup::WentOut);
    let names: Vec<(&str, usize)> = months
        .iter()
        .map(|(name, rows)| (name.as_str(), rows.len()))
        .collect();
    let wanted = [
        ("December 2020", 2),
        ("November 2020", 1),
        ("November 2019", 1),
    ];
    assert_eq!(names, wanted);
    let months = build_months(rows, PostGroup::Ready);
    assert_eq!((months.len(), months[0].0.as_str()), (1, ""));
}

#[test]
fn list_groups_with_posts() {
    let counts = PostCounts {
        failed: 0,
        ready: 0,
        planned: 2,
        went_out: 1,
    };
    let rows = list_other_groups(counts, PostGroup::Ready);
    let labels: Vec<&str> = rows.iter().map(|(_, label)| label.as_str()).collect();
    assert_eq!(labels, ["2 posts in Planned", "1 post in Went out"]);
    assert!(list_other_groups(PostCounts::default(), PostGroup::Ready).is_empty());
}
