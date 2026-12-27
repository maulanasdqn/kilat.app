use serde_json::json;
use serde_json::Value;

use super::*;

fn build_page(posts_left: usize, wait: &Value) -> IdeaPage {
    let page = json!({ "ideas": [], "has_products": true, "is_reading": false,
        "posts_left": posts_left, "needs_email": wait["stop"] == "email", "post_credits": 74,
        "wait": wait });
    serde_json::from_value(page).expect("The page is not valid.")
}

fn build_credit_wait(next: &Value) -> Value {
    json!({ "stop": "credits", "opens_at": next, "has_bigger_plan": true,
        "work": [{ "work": "post", "count": 27, "credits": 1_998 }] })
}

#[test]
fn format_used_credits() {
    let page = build_page(0, &build_credit_wait(&json!("2020-01-08T12:00:00Z")));
    assert!(page.is_stopped());
    let title = format_wait_title(4, &page.wait);
    assert_eq!(title, "4 ideas wait for new credits");
    let title = format_wait_title(1, &page.wait);
    assert_eq!(title, "1 idea waits for new credits");
    let line = "You made 27 posts with 1,998 credits. New credits come on January 8, 2020";
    assert_eq!(format_wait_line(&page.wait), line);
    let page = build_page(0, &build_credit_wait(&Value::Null));
    let line = "You made 27 posts with 1,998 credits";
    assert_eq!(format_wait_line(&page.wait), line);
}

#[test]
fn format_other_stops() {
    let page = build_page(0, &json!({ "stop": "email" }));
    assert_eq!(format_wait_title(2, &page.wait), "2 ideas wait for you");
    assert_eq!(format_wait_line(&page.wait), CONFIRM);
    let page = build_page(0, &json!({ "opens_at": "2020-01-01T00:00:00Z" }));
    let line = "No posts are left this month. New posts start on January 1, 2020";
    assert_eq!(format_wait_line(&page.wait), line);
    let closed = build_page(0, &json!({ "is_closed": true }));
    let ended = build_page(0, &json!({ "stop": "trial_over" }));
    assert!(!closed.is_stopped() && !ended.is_stopped());
}

#[test]
fn split_ideas_at_credits() {
    let page = build_page(2, &json!({ "opens_at": "2020-01-08T12:00:00Z" }));
    assert_eq!(
        format_split_title(&page, &[false; 2]),
        "You have credits for 2 posts"
    );
    let line = "The next 2 ideas wait until January 8, 2020";
    assert_eq!(format_split_line(2, &page), line);
    let title = format_split_title(&page, &[false, true, false]);
    assert_eq!(title, "You have credits for 2 posts and 1 carousel");
    let page = build_page(3, &json!({}));
    let line = "The next idea waits for new credits";
    assert_eq!(format_split_line(1, &page), line);
    assert_eq!(format_all_label(4), "Get credits for all 4");
    let page = build_page(2, &json!({ "stop": "email" }));
    assert_eq!(
        format_split_title(&page, &[false; 2]),
        "You can write 2 posts now"
    );
    let line = "Confirm your email to write the next 2 ideas";
    assert_eq!(format_split_line(2, &page), line);
}
