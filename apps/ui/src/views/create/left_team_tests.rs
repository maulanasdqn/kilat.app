use serde_json::json;

use super::*;

fn build_person(is_owner: bool) -> Person {
    let person = json!({
        "email": "robin@example.com", "is_confirmed": true, "is_team": false,
        "is_owner": is_owner, "brand_name": "Northbeam Coffee",
    });
    serde_json::from_value(person).expect("The person was not read.")
}

#[test]
fn find_end_of_team() {
    let (editor, owner) = (build_person(false), build_person(true));
    let problem = build_left_problem(&editor, &owner).expect("The team has an end.");
    let title = "You are not in the team of Northbeam Coffee now";
    assert_eq!(problem.title, title);
    assert!(build_left_problem(&editor, &editor).is_none());
    assert!(build_left_problem(&owner, &owner).is_none());
}
