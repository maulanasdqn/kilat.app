use serde_json::json;
use serde_json::Value;

use super::*;

fn find_stop(credits: &Value, is_owner: bool) -> Option<CardStop> {
    let allowance = json!({
        "posts_left": 3, "monthly_posts": 5, "opens_on": "2027-01-01", "credits": credits
    });
    let allowance = serde_json::from_value(allowance).expect("The allowance is not valid.");
    find_card_stop(Some(&allowance), is_owner)
}

#[test]
fn stop_with_few_credits() {
    let few = json!({ "post": 40, "carousel": 74, "left": 50, "can_pay": true });
    assert_eq!(find_stop(&few, true), Some(CardStop::Credits));
    let full = json!({ "post": 40, "carousel": 74, "left": 74, "can_pay": true });
    assert_eq!(find_stop(&full, true), None);
    let team = json!({ "post": 40, "carousel": 74, "left": 50, "can_pay": false });
    assert_eq!(find_stop(&team, false), Some(CardStop::Credits));
    assert_eq!(find_stop(&team, true), None);
    assert_eq!(find_stop(&Value::Null, true), None);
}

#[test]
fn stop_at_the_end() {
    let over = json!({ "post": 74, "carousel": 74, "left": 0, "can_pay": true,
        "stop": "trial_over" });
    assert_eq!(find_stop(&over, true), Some(CardStop::Credits));
    let email = json!({ "post": 74, "carousel": 74, "left": 400, "can_pay": true,
        "stop": "email" });
    assert_eq!(find_stop(&email, true), Some(CardStop::Email));
}
