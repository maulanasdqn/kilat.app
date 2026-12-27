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
