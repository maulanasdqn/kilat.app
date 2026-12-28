use super::*;

const BOARD: &str = include_str!("../../api/samples/project_board.json");

#[test]
fn format_family_of_card() {
    let mut board: Board = serde_json::from_str(BOARD).unwrap();
    assert_eq!(format_family(&board, &board.cards[0]), None);
    for card in &mut board.cards[1..] {
        card.main_id = Some("a".to_string());
    }
    let text = format_family(&board, &board.cards[0]);
    assert_eq!(text.as_deref(), Some("1 of 2"));
    let text = format_family(&board, &board.cards[1]);
    assert_eq!(text.as_deref(), Some("part of SAL-4"));
}

#[test]
fn format_loss_of_smaller() {
    assert_eq!(format_smaller_loss(1), "1 smaller issue goes with it");
    assert_eq!(format_smaller_loss(4), "4 smaller issues go with it");
}
