use super::*;

const BOARD: &str = include_str!("samples/project_board.json");

fn build_board() -> Board {
    let mut board: Board = serde_json::from_str(BOARD).unwrap();
    for card in &mut board.cards[1..] {
        card.main_id = Some("a".to_string());
    }
    board
}

fn run_circle(board: &mut Board, id: &str) -> Option<String> {
    let card = board.find_card(id).cloned()?;
    let turn = board.find_circle_turn(&card)?;
    board.move_card(&turn);
    board.find_card(id).map(|card| card.status_id.clone())
}

#[test]
fn count_smaller_of_card() {
    let board = build_board();
    let sum = Some(SmallerSum { done: 1, all: 2 });
    assert_eq!(board.count_smaller("a"), sum);
    assert_eq!(board.count_smaller("b"), None);
    assert_eq!(board.count_open(), (1, 360_000));
    let ids: Vec<String> = board
        .list_smaller("a")
        .into_iter()
        .map(|card| card.id)
        .collect();
    assert_eq!(ids, ["c", "b"]);
}

#[test]
fn find_status_of_circle() {
    let mut board = build_board();
    assert_eq!(run_circle(&mut board, "b").as_deref(), Some("s2"));
    assert_eq!(board.count_smaller("a").unwrap().done, 2);
    assert_eq!(board.find_card("a").unwrap().status_id, "s1");
    assert_eq!(run_circle(&mut board, "b").as_deref(), Some("s1"));
    assert_eq!(run_circle(&mut board, "c").as_deref(), Some("s1"));
}

#[test]
fn show_card_without_main() {
    let mut board = build_board();
    board.cards.remove(0);
    let card = board.find_card("b").cloned().unwrap();
    assert!(board.find_main(&card).is_none());
    assert_eq!(board.count_open(), (1, 180_000));
}
