use super::*;
use crate::api::project_types::Board;

const BOARD: &str = include_str!("../../api/samples/project_board.json");

fn sort_ids(column: ListColumn, is_down: bool) -> Vec<String> {
    let mut board: Board = serde_json::from_str(BOARD).unwrap();
    board.cards[1].day = Some("2026-12-30".to_string());
    let team = ListTeam {
        project: &board.project,
        people: &board.people,
    };
    let cards = ListOrder { column, is_down }.sort_cards(board.cards.clone(), team);
    cards.into_iter().map(|card| card.id).collect()
}

#[test]
fn sort_each_column() {
    assert_eq!(sort_ids(ListColumn::Day, false), ["b", "a", "c"]);
    assert_eq!(sort_ids(ListColumn::Day, true), ["a", "b", "c"]);
    assert_eq!(sort_ids(ListColumn::Value, false), ["c", "b", "a"]);
    assert_eq!(sort_ids(ListColumn::Number, true), ["b", "a", "c"]);
    assert_eq!(sort_ids(ListColumn::Title, false), ["a", "b", "c"]);
    for column in [ListColumn::Label, ListColumn::Priority, ListColumn::Person] {
        assert_eq!(sort_ids(column, false), ["a", "b", "c"]);
        assert_eq!(sort_ids(column, true)[0], "a");
    }
}

#[test]
fn move_order_twice() {
    let first = ListOrder::default();
    let next = first.build_next(ListColumn::Day);
    assert!(next.is_down);
    assert!(!next.build_next(ListColumn::Day).is_down);
    assert!(!next.build_next(ListColumn::Value).is_down);
}
