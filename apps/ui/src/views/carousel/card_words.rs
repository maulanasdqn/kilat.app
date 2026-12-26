use crate::api::carousel_types::Card;
use crate::api::carousel_types::CardColor;
use crate::api::carousel_types::MAX_LARGE;
use crate::api::carousel_types::MAX_SMALL;
use crate::api::carousel_types::MIN_CARDS;
use crate::api::post_types::Allowance;
use crate::views::format::format_noun_count;

const ROW_EDGES: f64 = 20.0;
const DARK_LIMIT: u32 = 420;
const NEAR: usize = 20;

pub fn find_shown_place((left, width, full): (f64, f64, f64), count: usize) -> usize {
    let last = count.saturating_sub(1);
    if left + width >= full - 4.0 {
        return last;
    }
    let places = 0..=last;
    let read_number = |place: usize| u32::try_from(place).map_or(1.0, f64::from);
    let step = (full - ROW_EDGES) / read_number(count.max(1));
    let near = |place: &usize| read_number(*place) * step - left > -step / 2.0;
    places.into_iter().find(near).unwrap_or(last)
}

pub fn format_offer(allowance: Option<&Allowance>) -> String {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref());
    let price = credits
        .map(|credits| credits.carousel)
        .filter(|price| *price > 0);
    price.map_or_else(
        || "Make a carousel".to_string(),
        |price| format!("Make a carousel, {}", format_noun_count(price, "credit")),
    )
}

pub fn format_large_left(text: &str) -> String {
    let left = MAX_LARGE.saturating_sub(text.trim().chars().count());
    format!(
        "{} left",
        format_noun_count(i64::try_from(left).unwrap_or(0), "letter")
    )
}

pub fn format_small_left(text: &str) -> String {
    let left = MAX_SMALL.saturating_sub(text.trim().chars().count());
    if left > NEAR {
        return "You can leave it empty".to_string();
    }
    format!(
        "{} left",
        format_noun_count(i64::try_from(left).unwrap_or(0), "letter")
    )
}

pub fn get_words_color(color: &CardColor) -> &'static str {
    let part = |start: usize| {
        let part = color.color.get(start..start + 2).unwrap_or("00");
        u32::from_str_radix(part, 16).unwrap_or_default()
    };
    if part(1) + part(3) + part(5) > DARK_LIMIT {
        "#000000"
    } else {
        "#FFFFFF"
    }
}

pub fn replace_card(cards: &[Card], (place, card): (usize, &Card)) -> Vec<Card> {
    let mut cards = cards.to_vec();
    if let Some(old) = cards.get_mut(place) {
        *old = Card {
            large: card.large.trim().to_string(),
            small: card.small.trim().to_string(),
            ..card.clone()
        };
    }
    cards
}

pub fn remove_card(cards: &[Card], place: usize) -> Option<Vec<Card>> {
    let mut cards = cards.to_vec();
    if cards.len() <= MIN_CARDS || place >= cards.len() {
        return None;
    }
    cards.remove(place);
    Some(cards)
}

#[cfg(test)]
#[path = "card_words_tests.rs"]
mod tests;
