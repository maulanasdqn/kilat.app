use super::*;

fn build_person(role: &str, is_you: bool) -> serde_json::Value {
    serde_json::json!({ "id": "a1", "email": "robin@example.com", "role": role, "is_you": is_you })
}

fn build_team(own_role: &str, other_role: &str) -> Team {
    let people = [
        build_person(own_role, true),
        build_person(other_role, false),
    ];
    let team = serde_json::json!({
        "people": people, "invites": [], "max": 3, "can_invite": true
    });
    serde_json::from_value(team).expect("The team has a wrong shape.")
}

#[test]
fn show_action_of_person() {
    let team = build_team("owner", "editor");
    assert_eq!(find_person_action(&team, &team.people[0]), None);
    let action = find_person_action(&team, &team.people[1]);
    assert_eq!(action, Some("Change"));
    let team = build_team("editor", "owner");
    assert_eq!(find_person_action(&team, &team.people[0]), Some("Leave"));
    assert_eq!(find_person_action(&team, &team.people[1]), None);
    let team = build_team("editor", "editor");
    assert_eq!(find_person_action(&team, &team.people[1]), None);
}

#[test]
fn count_free_places() {
    let mut team = build_team("owner", "editor");
    assert!(!team.is_full());
    team.max = 2;
    assert!(team.is_full());
    assert_eq!(format_people_limit(2), "Your plan is for 2 people");
    assert_eq!(format_people_limit(1), "Your plan is for 1 person");
}

fn build_member(is_you: bool, has_weekly: bool) -> TeamPerson {
    TeamPerson {
        id: "p1".to_string(),
        email: "robin@example.com".to_string(),
        role: TeamRole::Editor,
        is_you,
        has_weekly,
    }
}

#[test]
fn write_end_words() {
    let [title, detail, button] = build_end_words(&build_member(false, false));
    assert_eq!(title, "Remove robin@example.com?");
    assert_eq!(button, "Remove from the team");
    assert!(!detail.contains("each week"));
    let [_, detail, _] = build_end_words(&build_member(false, true));
    assert!(detail.contains("kilat makes the posts of each week for you then"));
    let [title, detail, _] = build_end_words(&build_member(true, true));
    assert_eq!(title, "Leave the team?");
    assert!(detail.contains("The owner gets the posts"));
}

#[test]
fn write_invite_words() {
    let invite = Invite {
        email: "robin@example.com".to_string(),
        sender_email: "mara@example.com".to_string(),
        brand_name: Some("Northbeam".to_string()),
        has_account: false,
    };
    assert_eq!(format_join_title(&invite), "Make posts for Northbeam");
    let detail = "mara@example.com wants you in the team. You log in with robin@example.com";
    assert_eq!(format_join_detail(&invite), detail);
    let person = build_team("owner", "editor").people.remove(1);
    assert_eq!(format_person_name(&person), "robin@example.com");
}
