use chrono::Utc;

use super::*;
use crate::domain::project::{ProjectColor, ProjectDraft, ProjectTemplate};

fn build_project() -> Project {
    let draft = ProjectDraft {
        name: "Sales".to_string(),
        short_name: "SAL".to_string(),
        template: ProjectTemplate::Sales,
    };
    draft.build_project("USD", Utc::now()).unwrap()
}

fn build_part(name: &str) -> PartDraft {
    PartDraft {
        name: name.to_string(),
        color: ProjectColor::Purple,
    }
}

#[test]
fn add_status_before_end() {
    let mut project = build_project();
    project.add_status(&build_part("Sample sent")).unwrap();
    let status = &project.statuses[4];
    assert_eq!(status.name, "Sample sent");
    assert!(!status.is_fixed);
    assert_eq!(project.statuses[5].name, "Win");
}

#[test]
fn reject_same_status_name() {
    let mut project = build_project();
    assert!(project.add_status(&build_part(" emailed ")).is_err());
    let id = project.statuses[1].id;
    assert!(project.update_status(id, &build_part("Emailed")).is_ok());
    assert!(project.update_status(id, &build_part("Win")).is_err());
}

#[test]
fn hold_type_after_rename() {
    let mut project = build_project();
    let id = project.statuses[4].id;
    project.update_status(id, &build_part("Customer")).unwrap();
    assert_eq!(project.statuses[4].name, "Customer");
    assert_eq!(project.statuses[4].status_type, StatusType::Done);
}

#[test]
fn hold_template_status() {
    let mut project = build_project();
    let id = project.statuses[0].id;
    assert!(project.remove_status(id, None).is_err());
    project.add_status(&build_part("Sample sent")).unwrap();
    let own = project.statuses[4].id;
    assert!(project.remove_status(own, Some(own)).is_err());
    project.remove_status(own, Some(id)).unwrap();
    assert_eq!(project.statuses.len(), 6);
}

#[test]
fn move_status_to_end() {
    let mut project = build_project();
    let id = project.statuses[0].id;
    project.move_status(id, 99).unwrap();
    assert_eq!(project.statuses[5].id, id);
    project.move_status(id, 0).unwrap();
    assert_eq!(project.statuses[0].id, id);
}

#[test]
fn update_labels_of_project() {
    let mut project = build_project();
    let id = project.add_label(&build_part("Coffee")).unwrap();
    assert!(project.add_label(&build_part("coffee")).is_err());
    project.update_label(id, &build_part("Tea")).unwrap();
    assert_eq!(project.labels[0].name, "Tea");
    project.remove_label(id);
    assert!(project.labels.is_empty());
}
