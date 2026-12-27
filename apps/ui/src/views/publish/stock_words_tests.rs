use serde_json::json;

use super::*;
use crate::route::Route;
use crate::views::publish::plan_words::find_plan_problem;
use crate::views::publish::plan_words::find_problem_page;
use crate::views::publish::plan_words::format_problem_title;

fn build_post(step: &str, has_plan: bool) -> Post {
    let plan = has_plan.then(|| json!({ "places": ["instagram"] }));
    serde_json::from_value(json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "Slow mornings", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 1, "plan": plan,
        "stock_stop": { "step": step, "looked_at": "2026-12-27T08:00:00Z", "person_id": null },
    }))
    .expect("The post is not valid.")
}

#[test]
fn show_sold_out_post() {
    let post = build_post("open", true);
    assert!(post.is_stopped());
    assert_eq!(find_plan_problem(&post).as_deref(), Some(STOCK_LABEL));
    assert!(matches!(find_problem_page(&post), Route::PhonePost { .. }));
    assert_eq!(format_problem_title(&post), "House Blend is sold out");
    let help = format_wait_help(&post);
    assert!(help.contains("an email when House Blend is back"), "{help}");
}

#[test]
fn find_line_of_stock() {
    let find = |step, has_plan| find_stock_line(&build_post(step, has_plan));
    let waits = find("wait", false);
    assert_eq!(waits.as_deref(), Some("Waits until House Blend is back"));
    assert_eq!(find("back", false).as_deref(), Some("House Blend is back"));
    assert_eq!(find("anyway", true), None);
    assert!(!build_post("anyway", true).is_stopped());
}
