use chrono::{Days, Duration};
use uuid::Uuid;

use super::*;
use crate::domain::project::ProjectDraft;
use crate::domain::project_card::CardFields;

pub fn build_moment() -> DateTime<Utc> {
    let now = "2026-12-28T14:00:00Z".parse();
    now.expect("The time is not valid.")
}

pub fn build_test_project(template: ProjectTemplate) -> Project {
    let draft = ProjectDraft {
        name: "Sales".to_string(),
        short_name: "SAL".to_string(),
        template,
    };
    let project = draft.build_project("USD", build_moment());
    project.expect("The project is not valid.")
}

pub fn build_test_card(project: &Project, (title, place): (&str, usize)) -> ProjectCard {
    ProjectCard {
        id: Uuid::new_v4(),
        project_id: project.id,
        number: 7,
        status_id: project.statuses[place].id,
        place: 0,
        main_id: None,
        old_status_id: None,
        fields: CardFields {
            title: title.to_string(),
            day: Some(build_moment().date_naive()),
            ..CardFields::default()
        },
        moved_at: build_moment(),
        created_at: build_moment(),
    }
}

pub fn build_due((title, place): (&str, usize), late: u64, moved: i64) -> Option<DueCard> {
    let project = build_test_project(ProjectTemplate::Sales);
    let mut card = build_test_card(&project, (title, place));
    card.fields.day = card.fields.day.map(|day| day - Days::new(late));
    card.moved_at = build_moment() - Duration::days(moved);
    DueCard::build((&project, card), (Tz::UTC, build_moment()))
}

#[test]
fn format_step_of_card() {
    let format = |place, moved| build_due(("Inn", place), 0, moved).map(|due| due.format_detail());
    assert_eq!(format(1, 6).as_deref(), Some("You emailed them 6 days ago"));
    assert_eq!(format(2, 1).as_deref(), Some("They replied yesterday"));
    assert_eq!(format(3, 4).as_deref(), Some("In Negotiate for 4 days"));
    assert_eq!(format(0, 0).as_deref(), Some("In Candidate"));
    assert_eq!(
        format(0, 1).as_deref(),
        Some("In Candidate since yesterday")
    );
    assert_eq!(format(4, 0), None);
    assert_eq!(format(5, 0), None);
}

#[test]
fn format_late_days() {
    let format = |late| build_due(("Inn", 1), late, 0).and_then(|due| due.format_late());
    assert_eq!(format(0), None);
    assert_eq!(format(1).as_deref(), Some("1 day late"));
    assert_eq!(format(2).as_deref(), Some("2 days late"));
}

#[test]
fn hide_future_and_archived() {
    let mut project = build_test_project(ProjectTemplate::Development);
    let mut card = build_test_card(&project, ("Menu", 1));
    let moment = (Tz::UTC, build_moment());
    let due = DueCard::build((&project, card.clone()), moment);
    let due = due.expect("The issue is not due.");
    assert_eq!(due.build_key(), format!("card:{}:2026-12-28", card.id));
    card.fields.day = card.fields.day.map(|day| day + Days::new(1));
    assert!(DueCard::build((&project, card.clone()), moment).is_none());
    card.fields.day = Some(build_moment().date_naive());
    project.archived_at = Some(build_moment());
    assert!(DueCard::build((&project, card), moment).is_none());
}

#[test]
fn use_day_of_zone() {
    let project = build_test_project(ProjectTemplate::Sales);
    let mut card = build_test_card(&project, ("Inn", 1));
    card.fields.day = card.fields.day.map(|day| day + Days::new(1));
    let late = build_moment() + Duration::hours(4);
    let is_due = |zone| DueCard::build((&project, card.clone()), (zone, late)).is_some();
    assert!(is_due(Tz::Asia__Jakarta));
    assert!(!is_due(Tz::America__New_York));
}

#[test]
fn format_value_of_card() {
    assert_eq!(format_card_value(480_000, "USD"), "$4,800");
    assert_eq!(format_card_value(123_456_789, "EUR"), "€1,234,567.89");
    assert_eq!(format_card_value(99_900, "GBP"), "£999");
}
