use super::*;
use crate::api::project_types::Board;

const BOARD: &str = include_str!("../../api/samples/project_board.json");

fn list_shown(change: impl Fn(&mut BoardFilter)) -> Vec<String> {
    let board: Board = serde_json::from_str(BOARD).unwrap();
    let mut filter = BoardFilter::default();
    change(&mut filter);
    let view = BoardView::build(filter, &board, Some("me".to_string()));
    let shown = board.cards.iter().filter(|card| view.has_card(card));
    shown.map(|card| card.id.clone()).collect()
}

#[test]
fn find_in_each_field() {
    let search = |text: &str| list_shown(|filter| filter.search = text.to_string());
    assert_eq!(search(" fern "), ["a"]);
    assert_eq!(search("SAL-7"), ["b"]);
    assert_eq!(search("kitchen manager"), ["a"]);
    assert_eq!(search("kitchen@"), ["a"]);
    assert_eq!(search(""), ["a", "b", "c"]);
    assert!(search("nothing").is_empty());
}

#[test]
fn match_each_group() {
    assert_eq!(
        list_shown(|filter| filter.person = PersonFilter::Mine),
        ["a"]
    );
    let nobody = |filter: &mut BoardFilter| filter.person = PersonFilter::Nobody;
    assert_eq!(list_shown(nobody), ["b", "c"]);
    let label = |filter: &mut BoardFilter| filter.set_label("l".to_string());
    assert_eq!(list_shown(label), ["a"]);
    let both = |filter: &mut BoardFilter| {
        filter.set_label("l".to_string());
        filter.set_label(EMPTY_LABEL.to_string());
    };
    assert_eq!(list_shown(both), ["a", "b", "c"]);
    let two = |filter: &mut BoardFilter| {
        nobody(filter);
        filter.set_priority(CardPriority::High);
    };
    assert!(list_shown(two).is_empty());
    let gone = |filter: &mut BoardFilter| filter.set_label("gone".to_string());
    assert_eq!(list_shown(gone).len(), 3);
}

#[test]
fn write_filter_in_address() {
    let filter = BoardFilter {
        search: "tea & coffee".to_string(),
        person: PersonFilter::Mine,
        label_ids: vec!["l".to_string(), EMPTY_LABEL.to_string()],
        priorities: vec![CardPriority::Urgent, CardPriority::Low],
        ..BoardFilter::default()
    };
    let text = filter.to_string();
    let text = text.replace("%25", "%").replace("%2526", "%26");
    assert!(text.ends_with("&person=mine&label=l.none&priority=urgent.low"));
    assert_eq!(BoardFilter::from(text.as_str()), filter);
    assert_eq!(filter.count_groups(), 3);
    assert_eq!(BoardFilter::default().to_string(), "");
    assert!(!BoardFilter::from("person=all&priority=x").is_on());
}

#[test]
fn find_card_with_nobody() {
    let mut board: Board = serde_json::from_str(BOARD).unwrap();
    board.people.clear();
    let filter = BoardFilter {
        person: PersonFilter::Nobody,
        ..BoardFilter::default()
    };
    let view = BoardView::build(filter, &board, None);
    assert_eq!(view.count_shown(&board.cards).0, 3);
}

#[test]
fn hold_view_and_card() {
    let text = "q=fern&day=late.none&view=list&card=7";
    let filter = BoardFilter::from(text);
    assert_eq!(filter.times, [PlanTime::Late, PlanTime::Empty]);
    assert_eq!(filter.view, Some(ProjectView::List));
    assert_eq!(filter.card, Some(7));
    assert_eq!(filter.count_groups(), 1);
    let again = BoardFilter::from(filter.to_string().as_str());
    assert_eq!(again.to_string(), filter.to_string());
    let only_view = BoardFilter::from("view=board&card=x");
    assert!(!only_view.is_on());
    assert_eq!(
        (only_view.view, only_view.card),
        (Some(ProjectView::Board), None)
    );
}

#[test]
fn hide_closed_without_day() {
    let empty = |filter: &mut BoardFilter| filter.set_time(PlanTime::Empty);
    assert_eq!(list_shown(empty), ["b"]);
}
