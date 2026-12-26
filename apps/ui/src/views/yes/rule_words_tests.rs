use serde_json::json;

use super::*;

const PEOPLE: [&str; 2] = ["alex@example.com", "kim@example.com"];

fn list_labels(has_editor: bool, count: usize) -> Vec<String> {
    let guests = PEOPLE[..count].iter().map(ToString::to_string);
    let choices = list_rule_choices(has_editor, &guests.collect::<Vec<_>>());
    choices.into_iter().map(|choice| choice.label).collect()
}

fn build_team(rule: &str, (people, guests): (usize, usize)) -> Team {
    let build = |role: &str| json!({ "id": "a1", "email": "nora@example.com", "role": role, "is_you": role == "owner" });
    let people: Vec<_> = ["owner", "editor"][..people]
        .iter()
        .map(|role| build(role))
        .collect();
    let guests = PEOPLE[..guests].iter();
    let guests = guests.map(|email| json!({ "id": email, "email": email, "is_stopped": false }));
    let team = json!({
        "people": people, "invites": [], "max": 3, "can_invite": true,
        "yes_rule": rule, "guests": guests.collect::<Vec<_>>(),
    });
    serde_json::from_value(team).expect("The team has a wrong shape.")
}

#[test]
fn list_choices_of_owner() {
    assert_eq!(list_labels(false, 1), ["alex@example.com", "You"]);
    assert_eq!(list_labels(true, 0), ["You", "The person who made it"]);
    assert_eq!(
        list_labels(true, 1),
        [
            "You or alex@example.com",
            "alex@example.com",
            "The person who made it"
        ]
    );
    assert_eq!(
        list_labels(true, 2),
        [
            "You or 2 others",
            "One of 2 others",
            "The person who made it"
        ]
    );
}

#[test]
fn write_rule_for_editor() {
    let guests = PEOPLE.map(String::from);
    let write = |rule, count: usize| format_team_rule(rule, &guests[..count]);
    assert_eq!(write(YesRule::Nobody, 1), None);
    assert_eq!(
        write(YesRule::Team, 1).as_deref(),
        Some("The owner or alex@example.com says yes to each post")
    );
    assert_eq!(
        write(YesRule::Guest, 1).as_deref(),
        Some("alex@example.com says yes to each post")
    );
    assert_eq!(
        write(YesRule::Guest, 2).as_deref(),
        Some("One of 2 others says yes to each post")
    );
}

#[test]
fn write_count_of_asks() {
    assert_eq!(
        format_planned_asks(2, None),
        "2 planned posts wait for your yes"
    );
    assert_eq!(
        format_planned_asks(1, Some(PEOPLE[0])),
        "1 planned post waits for the yes of alex@example.com"
    );
}

#[test]
fn write_work_of_guest() {
    let find = |rule, count| find_guest_work(&build_team(rule, count));
    assert!(find("nobody", (1, 0)).contains("also yours"));
    assert!(find("nobody", (2, 0)).contains("Your own posts do not wait"));
    assert!(find("guest", (2, 1)).contains("also yours"));
    assert!(find("nobody", (1, 1)).contains("No post waits now"));
    let find = |rule, count| find_guest_end(&build_team(rule, count));
    assert!(find("guest", (1, 1)).contains("Your next posts go out"));
    assert!(find("team", (2, 1)).ends_with("for your yes"));
    assert!(find("guest", (1, 2)).ends_with("The others can still say yes"));
}
