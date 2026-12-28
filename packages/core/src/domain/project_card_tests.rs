use chrono::Utc;

use super::*;
use crate::domain::project::{PartDraft, ProjectColor, ProjectDraft, ProjectTemplate};

fn build_project() -> Project {
    let draft = ProjectDraft {
        name: "Sales".to_string(),
        short_name: "SAL".to_string(),
        template: ProjectTemplate::Sales,
    };
    draft.build_project("USD", Utc::now()).unwrap()
}

fn build_fields() -> CardFields {
    CardFields {
        title: " Harbor Roast ".to_string(),
        email: "kitchen@example.com".to_string(),
        value: Some(360_000),
        ..CardFields::default()
    }
}

#[test]
fn hold_known_labels() {
    let mut project = build_project();
    let color = ProjectColor::Blue;
    let draft = PartDraft {
        name: "Coffee".to_string(),
        color,
    };
    let label = project.add_label(&draft).unwrap();
    let person = Uuid::new_v4();
    let fields = CardFields {
        label_ids: vec![label, Uuid::new_v4(), label],
        person_id: Some(person),
        ..build_fields()
    };
    let clean = fields.build_clean(&project, &[person]).unwrap();
    assert_eq!(clean.title, "Harbor Roast");
    assert_eq!(clean.label_ids, vec![label]);
    assert_eq!(clean.person_id, Some(person));
    let clean = fields.build_clean(&project, &[]).unwrap();
    assert_eq!(clean.person_id, None);
}

#[test]
fn reject_wrong_card() {
    let project = build_project();
    let empty = CardFields::default();
    assert!(empty.build_clean(&project, &[]).is_err());
    let wrong = CardFields {
        value: Some(-1),
        ..build_fields()
    };
    assert!(wrong.build_clean(&project, &[]).is_err());
    for email in [
        "kitchen",
        "a@b",
        "a@b.com?cc=x@y.com",
        "a b@c.com",
        "@c.com",
    ] {
        let wrong = CardFields {
            email: email.to_string(),
            ..build_fields()
        };
        assert!(wrong.build_clean(&project, &[]).is_err(), "{email}");
    }
}

#[test]
fn set_only_the_day() {
    let day = NaiveDate::from_ymd_opt(2027, 1, 5);
    let build = |value| CardChange(serde_json::Map::from_iter([("day".to_string(), value)]));
    let set = build(serde_json::json!("2027-01-05"));
    let fields = build_fields().build_changed(&set).unwrap();
    let clean = fields.build_clean(&build_project(), &[]).unwrap();
    assert_eq!((clean.day, clean.value), (day, Some(360_000)));
    assert_eq!(clean.build_change(&set).0, set.0);
    let empty = build(serde_json::Value::Null);
    assert_eq!(clean.build_changed(&empty).unwrap().day, None);
    let wrong = build(serde_json::json!("2027-02-30"));
    assert!(clean.build_changed(&wrong).is_err());
}

#[test]
fn hold_card_website() {
    let build = |name: &str, value: &str| {
        CardChange(serde_json::Map::from_iter([(
            name.to_string(),
            serde_json::json!(value),
        )]))
    };
    let set = build("website", "https://Fern.com/about");
    let fields = build_fields().build_changed(&set).unwrap();
    let clean = fields.build_clean(&build_project(), &[]).unwrap();
    assert_eq!(clean.website.as_deref(), Some("fern.com"));
    let none = CardFields {
        website: Some(String::new()),
        ..clean.clone()
    };
    let email = build("email", "new@oak.com");
    assert_eq!(none.build_changed(&email).unwrap().website, None);
    let same = clean.build_changed(&email).unwrap();
    assert_eq!(same.website.as_deref(), Some("fern.com"));
    assert_eq!(same.build_change(&email).0.len(), 2);
    let wrong = clean.build_changed(&build("website", "gmail.com")).unwrap();
    assert!(wrong.build_clean(&build_project(), &[]).is_err());
}
