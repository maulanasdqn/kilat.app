use super::*;
use crate::domain::card_color::list_card_colors;

fn build_colors() -> Vec<CardColor> {
    list_card_colors(&["#0D3B32".to_string(), "#E8B04A".to_string()])
}

fn build_rows(count: usize) -> Vec<CardWords> {
    let rows = (0..count).map(|place| CardWords {
        large: format!("Idea {}", ["one", "two", "three", "four", "five"][place]),
        small: String::new(),
    });
    rows.collect()
}

fn build_carousel() -> Carousel {
    let started = Carousel::start(None, ("Northbeam", build_colors()), Utc::now());
    started.build_written(build_rows(5))
}

fn list_colors(carousel: &Carousel) -> Vec<&str> {
    let cards = carousel.cards.iter();
    cards.map(|card| card.color.as_str()).collect()
}

#[test]
fn set_card_colors() {
    let carousel = build_carousel();
    assert_eq!(carousel.state, PostState::Ready);
    let (green, yellow, light) = ("#0D3B32", "#E8B04A", "#F5EFE4");
    let first = [green, yellow, light, green, yellow];
    assert_eq!(list_colors(&carousel), first);
    let mut looks = vec![carousel.clone()];
    for _ in 0..5 {
        let next = looks.last().map(|old| old.build_new_look(build_colors()));
        looks.extend(next);
    }
    let mut colors: Vec<Vec<&str>> = looks.iter().map(list_colors).collect();
    for row in &colors {
        assert!(row.windows(2).all(|pair| pair[0] != pair[1]), "{row:?}");
    }
    colors.sort_unstable();
    colors.dedup();
    assert_eq!(colors.len(), 6);
    let words = |row: &Carousel| -> Vec<String> {
        row.cards.iter().map(|card| card.large.clone()).collect()
    };
    assert_eq!(words(&looks[5]), words(&looks[0]));
}

#[test]
fn validate_changed_cards() {
    let carousel = build_carousel();
    let change = |set: &dyn Fn(&mut Vec<Card>)| {
        let mut cards = carousel.cards.clone();
        set(&mut cards);
        carousel.build_changed(&cards)
    };
    let saved = change(&|cards| cards[1].large = format!("  {}  ", "a".repeat(MAX_LARGE)));
    assert_eq!(saved.unwrap().cards[1].large.len(), MAX_LARGE);
    assert!(change(&|cards| cards[1].large = "a".repeat(MAX_LARGE + 1)).is_err());
    assert!(change(&|cards| cards[1].small = "a".repeat(MAX_SMALL + 1)).is_err());
    assert!(change(&|cards| cards[1].large = " ".to_string()).is_err());
    assert!(change(&|cards| cards[1].color = "#123456".to_string()).is_err());
    assert!(change(&|cards| cards.truncate(MIN_CARDS)).is_ok());
    assert!(change(&|cards| cards.truncate(MIN_CARDS - 1)).is_err());
}

#[test]
fn stop_late_work() {
    let now = Utc::now();
    let started = Carousel::start(None, ("", Vec::new()), now - chrono::Duration::minutes(5));
    let late = started.build_current(now);
    assert_eq!(late.state, PostState::Failed);
    assert!(!late.is_open());
    let old = build_carousel();
    let again = Carousel::start(
        Some(&old),
        ("", Vec::new()),
        now - chrono::Duration::minutes(5),
    );
    assert_eq!(again.state, PostState::Writing);
    let late = again.build_current(now);
    assert_eq!((late.state, late.cards.len()), (PostState::Ready, 5));
    assert_eq!(late.problem.as_deref(), Some(CAROUSEL_FAILED));
}
