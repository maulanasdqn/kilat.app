use super::*;
use crate::api::project_types::Board;

const BOARD: &str = include_str!("../../api/samples/project_board.json");

fn build_board() -> Board {
    serde_json::from_str(BOARD).unwrap()
}

#[test]
fn format_open_companies() {
    let sales = ProjectTemplate::Sales;
    assert_eq!(
        format_open_sum(sales, (9, 1_420_000), "USD"),
        "9 open companies, $14,200"
    );
    assert_eq!(
        format_open_sum(sales, (1, 90_050), "EUR"),
        "1 open company, €900.50"
    );
    let development = ProjectTemplate::Development;
    assert_eq!(format_open_sum(development, (0, 0), "USD"), "0 open issues");
}

#[test]
fn read_statuses_of_template() {
    assert_eq!(
        format_template_statuses(ProjectTemplate::Sales),
        "Candidate, Emailed, Replied, Negotiate, Win, Lose"
    );
    assert_eq!(
        format_template_statuses(ProjectTemplate::Development),
        "Backlog, Todo, In Progress, Review, Done"
    );
}

#[test]
fn parse_typed_value() {
    assert_eq!(parse_value(""), Ok(None));
    for text in ["3600", "3,600", "$3,600.00", "3.600,00", "3 600"] {
        assert_eq!(parse_value(text), Ok(Some(360_000)), "{text}");
    }
    assert_eq!(parse_value("12.5"), Ok(Some(1_250)));
    for text in ["-5", "ten", ",50", "99999999999"] {
        assert!(parse_value(text).is_err(), "{text}");
    }
}

#[test]
fn build_name_of_number() {
    assert_eq!(build_short_name("Sales"), "SAL");
    assert_eq!(build_short_name("My new shop"), "MYN");
    assert_eq!(build_short_name("é"), "");
    let board = build_board();
    assert_eq!(format_number(&board.project, &board.cards[0]), "SAL-4");
}

#[test]
fn hide_day_of_waiting() {
    let mut board = build_board();
    let card = board.cards[0].clone();
    let line = format_card_line(&board.project, &card);
    assert!(line.starts_with("$3,600"), "{line}");
    let empty = ProjectCard {
        value: None,
        ..card.clone()
    };
    assert!(!format_card_line(&board.project, &empty).contains('$'));
    board.project.statuses[0].status_type = StatusType::Waiting;
    assert_eq!(format_card_line(&board.project, &card), "$3,600");
    assert_eq!(format_phone_line(&board.project, &card), "SAL-4");
}

#[test]
fn format_shown_companies() {
    let sales = ProjectTemplate::Sales;
    assert_eq!(
        format_shown_sum(sales, (2, 600_000, 11), "USD"),
        "2 of 11 companies, $6,000"
    );
    assert_eq!(format_shown_sum(sales, (0, 0, 1), "USD"), "0 of 1 company");
}
