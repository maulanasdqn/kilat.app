use super::*;
use crate::domain::project_card::CardFields;

fn build_email() -> CardEmail {
    let now = Utc::now();
    let card = ProjectCard {
        id: Uuid::new_v4(),
        project_id: Uuid::new_v4(),
        number: 1,
        status_id: Uuid::new_v4(),
        place: 0,
        main_id: None,
        old_status_id: None,
        fields: CardFields {
            email: " Hello@Fern.com".to_string(),
            ..CardFields::default()
        },
        moved_at: now,
        created_at: now,
    };
    CardEmail::build((&card, None), 1)
}

#[test]
fn show_late_write() {
    let email = build_email();
    let soon = email.started_at + Duration::minutes(2);
    assert_eq!(email.clone().build_shown(soon).state, EmailState::Writing);
    let late = email.started_at + Duration::minutes(4);
    assert_eq!(email.build_shown(late).state, EmailState::Failed);
}

#[test]
fn count_writes() {
    let mut email = build_email();
    email.state = EmailState::Ready;
    assert!(email.is_open());
    email.writes = MOST_WRITES;
    assert!(!email.can_write_again());
}

#[test]
fn compare_address() {
    let email = build_email();
    assert!(email.is_for("hello@fern.com "));
    assert!(!email.is_for("sales@fern.com"));
}

#[test]
fn find_day_after_three() {
    let day = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
    assert_eq!(find_follow_day(day).to_string(), "2026-12-31");
}

#[test]
fn validate_own_words() {
    let words = |subject: &str, text: &str| EmailWords {
        subject: subject.to_string(),
        text: text.to_string(),
    };
    assert!(words("Hi", " ").build_own().is_err());
    assert!(words("", "Hello").build_own().is_err());
    assert!(words(&"a".repeat(121), "Hello").build_own().is_err());
    assert_eq!(words(" Hi ", "Hello").build_own().unwrap().subject, "Hi");
}
