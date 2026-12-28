use super::*;

const BOARD: &str = include_str!("samples/project_board.json");

fn build_board() -> Board {
    serde_json::from_str(BOARD).unwrap()
}

fn list_ids(board: &Board, status_id: &str) -> Vec<String> {
    let cards = board.list_column(status_id).into_iter();
    cards.map(|card| card.id).collect()
}

fn build_turn(status_id: &str, place: usize) -> CardTurn {
    CardTurn {
        card_id: "a".to_string(),
        status_id: status_id.to_string(),
        place,
    }
}

#[test]
fn count_open_without_end() {
    assert_eq!(build_board().count_open(), (2, 540_000));
}

#[test]
fn move_card_in_board() {
    let mut board = build_board();
    assert_eq!(list_ids(&board, "s1"), ["a", "b"]);
    board.move_card(&build_turn("s1", 1));
    assert_eq!(list_ids(&board, "s1"), ["b", "a"]);
    board.move_card(&build_turn("s2", 9));
    assert_eq!(list_ids(&board, "s1"), ["b"]);
    assert_eq!(list_ids(&board, "s2"), ["c", "a"]);
    assert_eq!(board.count_open(), (1, 180_000));
}

#[test]
fn save_card_in_board() {
    let mut board = build_board();
    let mut card = board.find_card("a").cloned().unwrap();
    card.title = "New name".to_string();
    board.save_card(card.clone());
    assert_eq!(board.cards.len(), 3);
    assert_eq!(board.find_card("a").unwrap().title, "New name");
    card.id = "d".to_string();
    board.save_card(card);
    assert_eq!(board.cards.len(), 4);
}

#[test]
fn copy_texts_of_cards() {
    let mut old = build_board();
    let mut new = old.clone();
    old.cards[0].text = "They open on Monday".to_string();
    new.cards.remove(1);
    new.copy_texts(&old);
    assert_eq!(new.cards[0].text, "They open on Monday");
    assert_eq!(new.cards.len(), old.cards.len() - 1);
}
