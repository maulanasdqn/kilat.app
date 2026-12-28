use super::*;
use crate::domain::project::{ProjectDraft, ProjectTemplate};
use crate::domain::project_card::CardFields;

fn build_day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, day).unwrap()
}

fn build_project() -> Project {
    let draft = ProjectDraft {
        name: "Sales".to_string(),
        short_name: "SAL".to_string(),
        template: ProjectTemplate::Sales,
    };
    draft.build_project("USD", Utc::now()).unwrap()
}

fn build_card(project: &Project, status: usize) -> ProjectCard {
    let fields = CardFields {
        title: "Fern Hotel".to_string(),
        email: "hello@fernhotel.com".to_string(),
        day: Some(build_day(4)),
        ..CardFields::default()
    };
    ProjectCard {
        id: Uuid::new_v4(),
        project_id: project.id,
        number: 1,
        status_id: project.statuses[status].id,
        place: 0,
        main_id: None,
        old_status_id: None,
        fields,
        moved_at: Utc::now(),
        created_at: Utc::now(),
    }
}

fn build_sent(card: &ProjectCard) -> CardEmail {
    let mut email = CardEmail::build((card, None), 1);
    email.state = EmailState::Ready;
    email.words.subject = "Two bags".to_string();
    email.sent_at = Some(Utc::now());
    email
}

#[test]
fn wait_for_day() {
    let project = build_project();
    let card = build_card(&project, 1);
    let email = build_sent(&card);
    let find = |card: &ProjectCard, day: u32| {
        find_next_turn((&project, card), Some(&email), build_day(day))
    };
    assert_eq!(find(&card, 3), None);
    assert_eq!(find(&card, 4), Some(2));
    let replied = build_card(&project, 2);
    assert_eq!(find(&replied, 4), None);
    let mut last = email.clone();
    last.turn = MOST_EMAILS;
    let pair = (&project, &card);
    assert_eq!(find_next_turn(pair, Some(&last), build_day(9)), None);
}

#[test]
fn find_first_turn() {
    let project = build_project();
    let day = build_day(4);
    let (new, moved) = (build_card(&project, 0), build_card(&project, 1));
    assert_eq!(find_next_turn((&project, &new), None, day), Some(1));
    assert_eq!(find_next_turn((&project, &moved), None, day), None);
}

#[test]
fn build_second_email() {
    let project = build_project();
    let card = build_card(&project, 1);
    let sent = build_sent(&card);
    let mut next = sent.clone().build_next(None);
    assert_eq!((next.turn, next.writes, next.sent_at), (2, 0, None));
    let last = next.last.clone().unwrap();
    assert_eq!(last.words.subject, "Two bags");
    let pair = (&project, &card);
    let emails = [sent.clone(), next.clone()];
    assert_eq!(WaitingEmail::build(pair, &emails, build_day(4)), None);
    next.state = EmailState::Ready;
    next.words.subject = "One question".to_string();
    let emails = [next, sent.clone()];
    let found = WaitingEmail::build(pair, &emails, build_day(1)).unwrap();
    assert_eq!((found.turn, found.last_sent_at), (2, sent.sent_at));
    assert_eq!(found.subject.as_deref(), Some("One question"));
    let due = WaitingEmail::build(pair, &emails[1..], build_day(4)).unwrap();
    assert_eq!((due.turn, due.subject), (2, None));
}

#[test]
fn hold_old_address() {
    let project = build_project();
    let mut card = build_card(&project, 1);
    let emails = [build_sent(&card)];
    card.fields.email = "new@fernhotel.com".to_string();
    let found = WaitingEmail::build((&project, &card), &emails, build_day(9));
    assert_eq!(found, None);
}
