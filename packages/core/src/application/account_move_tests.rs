use serde_json::json;

use super::*;

fn build_old() -> OldWorkspace {
    let row = json!({
        "id": "0f2c5a34-5d5a-4a3e-9f0e-0d9b8b1c0001", "time_zone": "Europe/Berlin",
        "created_at": "2026-11-02T08:00:00.123456+00:00",
        "people": [
            {"id": "aB3xK9", "email": "Mara@Example.com", "password_hash": "00:11",
             "is_confirmed": true, "is_closed": false, "has_second_step": false,
             "created_at": "2026-11-02T08:00:00+00:00"},
            {"id": "zZ7", "email": "old@example.com", "password_hash": null,
             "is_confirmed": false, "is_closed": true, "has_second_step": false,
             "created_at": "2026-11-02T08:00:00+00:00"}
        ],
        "brand": {"name": "North Roast", "about": "We roast coffee beans in small batches.",
            "products": ["Coffee beans"], "regions": ["DE", "IN", "DE"], "language": "de",
            "tone": "friendly", "rivals": ["Blue Cup", "!"]},
        "credits": {"id": "0f2c5a34-5d5a-4a3e-9f0e-0d9b8b1c0002", "plan": "trial",
            "starts_at": "2026-11-02T08:00:00+00:00", "ends_at": "2026-11-16T08:00:00+00:00",
            "granted": 230, "left": 140},
        "subscription": null, "open_until": null,
        "waiting": {"empty_drafts": 3, "channels": 2}
    });
    serde_json::from_value(row).expect("The old workspace did not load.")
}

#[test]
fn move_open_people() {
    let moved = build_moved(&build_old()).expect("The workspace has a person.");
    assert_eq!(moved.people.len(), 1);
    assert_eq!(moved.email, "mara@example.com");
    assert!(moved.people[0].confirmed_at.is_some());
    assert_eq!(moved.numbers.people, 1);
    assert_eq!(moved.numbers.credits, 140);
    assert_eq!(moved.waiting.empty_drafts, 3);
}

#[test]
fn build_same_ids() {
    let (one, two) = (build_moved(&build_old()), build_moved(&build_old()));
    let build_ids = |moved: Option<MovedWorkspace>| {
        moved.map(|moved| (moved.people[0].id, moved.people[0].membership_id))
    };
    assert_eq!(build_ids(one), build_ids(two));
}

#[test]
fn move_known_brand() {
    let moved = build_moved(&build_old()).expect("The workspace has a person.");
    let brand = moved.brand.expect("The brand did not move.");
    assert_eq!(brand.step, SetupStep::Done);
    assert_eq!(brand.product_types, ["Coffee beans"]);
    assert_eq!(moved.countries, ["DE"]);
    let writing = moved.writing.expect("The language did not move.");
    assert_eq!(
        (writing.language.as_str(), writing.asked),
        ("de", vec!["DE".into()])
    );
    assert_eq!(moved.follows.len(), 1);
}

#[test]
fn set_step_for_unknown() {
    let mut old = build_old();
    if let Some(brand) = old.brand.as_mut() {
        brand.about = "We read public numbers.".to_string();
        brand.products.clear();
    }
    let moved = build_moved(&old).expect("The workspace has a person.");
    let step = moved.brand.map(|brand| brand.step);
    assert_eq!(step, Some(SetupStep::Check));
}

#[test]
fn reject_closed_workspace() {
    let mut old = build_old();
    old.people.remove(0);
    assert!(build_moved(&old).is_none());
}

#[test]
fn move_without_password() {
    let mut old = build_old();
    let moved = build_moved(&old).expect("The workspace has a person.");
    assert_eq!(moved.people[0].password_hash, "00:11");
    old.people[0].has_second_step = true;
    let moved = build_moved(&old).expect("The workspace has a person.");
    assert_eq!(moved.people[0].password_hash, "");
}
