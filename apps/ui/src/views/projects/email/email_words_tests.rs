use super::*;
use crate::api::project_types::Board;

const DESK: &str = include_str!("../../../api/samples/card_email.json");
const BOARD: &str = include_str!("../../../api/samples/project_board.json");

fn build_desk() -> EmailDesk {
    serde_json::from_str(DESK).unwrap()
}

fn build_board() -> Board {
    serde_json::from_str(BOARD).unwrap()
}

#[test]
fn build_link_for_app() {
    let desk = build_desk();
    let email = desk.email.unwrap();
    let link = build_mail_link(&email.address, &email.words, desk.end.as_deref());
    let start = "mailto:hello@fernhotel.example?subject=Coffee%20for%20your%20breakfast%20room&body=Hello%2C%0D%0A%0D%0ACan";
    assert!(link.starts_with(start), "{link}");
    assert!(link.contains("bags%20%26%20a%20cup%3F"));
    assert!(link.ends_with("Reply%20%22no%22%20and%20we%20do%20not%20write%20again"));
}

#[test]
fn format_words_to_copy() {
    let desk = build_desk();
    let email = desk.email.unwrap();
    let text = format_copied(&email.words, desk.end.as_deref());
    assert!(text.starts_with("Coffee for your breakfast room\n\nHello,\n\n"));
    assert!(text.ends_with("we do not write again"));
}

#[test]
fn format_each_reason() {
    let email = build_desk().email.unwrap();
    let lines: Vec<String> = email.reasons.iter().map(format_reason).collect();
    let wanted = [
        "\"Breakfast from farms near us\"",
        "Roasted every Monday, from your facts",
    ];
    assert_eq!(lines, wanted);
    assert_eq!(
        format_site("https://fernhotel.example"),
        "See it on fernhotel.example"
    );
}

#[test]
fn find_turn_of_card() {
    let mut board = build_board();
    let mut waiting = board.project.statuses[0].clone();
    waiting.id = "waiting".to_string();
    waiting.status_type = StatusType::Waiting;
    board.project.statuses.push(waiting);
    let project = &board.project;
    let status = |kind: StatusType| {
        let mut statuses = project.statuses.iter();
        let status = statuses.find(|status| status.status_type == kind);
        status.unwrap().id.clone()
    };
    let mut card = board.cards[0].clone();
    card.status_id = status(StatusType::Waiting);
    let find = |desk: &EmailDesk, card: &ProjectCard| find_email_turn(desk, (project, card));
    let mut desk = build_desk();
    assert_eq!(find(&desk, &card), EmailTurn::Open);
    desk.email = None;
    assert_eq!(find(&desk, &card), EmailTurn::First);
    let next = find_next_status(project, &card).unwrap();
    assert_eq!(next.status_type, StatusType::Active);
    let mut moved = card.clone();
    moved.status_id = status(StatusType::Active);
    assert_eq!(find(&desk, &moved), EmailTurn::Own);
    desk.is_abroad = true;
    assert_eq!(find(&desk, &card), EmailTurn::Abroad);
    desk.price = None;
    assert_eq!(find(&desk, &card), EmailTurn::Own);
    desk.sent_count = 1;
    assert_eq!(find(&desk, &card), EmailTurn::Sent);
    desk.has_no = true;
    assert_eq!(find(&desk, &card), EmailTurn::Closed);
}
