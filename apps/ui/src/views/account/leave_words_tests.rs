use super::*;

const LEAVING: &str = r#"{"last_day":"January 24","brands":1,"posts":12,"planned":2,
    "other_people":0,"plan":{"days_left":14,"is_ending":false}}"#;
const LEFT: &str = r##"{"left_on":"December 25","last_day":"January 24","name":"Tally Jar",
    "color":"#0a0a0a","brands":1,"posts":12,"paid_until":null}"##;

fn read_leaving() -> Leaving {
    serde_json::from_str(LEAVING).expect("The answer has a different shape.")
}

fn read_left() -> LeftAccount {
    serde_json::from_str(LEFT).expect("The answer has a different shape.")
}

fn build_pair(name: &str, text: &str) -> WordPair {
    [name.to_string(), text.to_string()]
}

#[test]
fn list_what_stops() {
    let leaving = read_leaving();
    let wanted = [
        build_pair("Your plan", "Stops today"),
        build_pair("2 planned posts", "Will not go out"),
        build_pair("Our emails", "Stop today"),
    ];
    assert_eq!(list_leave_rows(&leaving), wanted);
    assert!(format_slow_note(&leaving).starts_with("We stop your plan"));
    let free = Leaving {
        planned: 0,
        plan: None,
        other_people: 1,
        ..leaving
    };
    let wanted = [
        build_pair("1 person of your team", "Cannot log in"),
        build_pair("Our emails", "Stop today"),
    ];
    assert_eq!(list_leave_rows(&free), wanted);
    assert!(format_slow_note(&free).starts_with("This takes"));
}

#[test]
fn write_end_and_days() {
    let leaving = read_leaving();
    assert_eq!(
        format_end(&leaving),
        "After January 24, nobody can open your brand, your 12 posts and your results again"
    );
    let editor = Leaving {
        brands: 0,
        ..leaving.clone()
    };
    assert!(format_end(&editor).starts_with("The posts that you made stay with the team"));
    let plan = leaving.plan.expect("The plan is missing.");
    assert_eq!(
        format_left_days(plan).as_deref(),
        Some("Your plan has 14 more days. You can stop only the plan, and use them first")
    );
    let over = LeavingPlan {
        days_left: 0,
        ..plan
    };
    assert_eq!(format_left_days(over), None);
}

#[test]
fn write_left_work() {
    let left = read_left();
    assert_eq!(format_left_work(&left), "12 posts and the results");
    let pair = LeftAccount {
        brands: 2,
        posts: 1,
        ..left
    };
    assert_eq!(
        format_left_work(&pair),
        "1 more brand. 1 post and the results"
    );
}
