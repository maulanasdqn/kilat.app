use std::ops::Range;

use super::post_check::build_number;
use super::shop::get_currency_decimals;

const CENTS: i64 = 100;
const GROUP_SIZE: usize = 3;
const ENGLISH: &str = "English";
const MONEY_WORDS: [&str; 15] = [
    "$",
    "\u{20ac}",
    "\u{a3}",
    "\u{a5}",
    "\u{20b9}",
    "rp",
    "kr",
    "z\u{142}",
    "dollar",
    "d\u{f3}lar",
    "euro",
    "pound",
    "pfund",
    "usd",
    "eur",
];

#[derive(Debug, Clone, Copy)]
pub struct PriceChange<'a> {
    pub old: i64,
    pub new: i64,
    pub currency: &'a str,
    pub language: &'a str,
}

fn list_number_places(text: &str) -> Vec<Range<usize>> {
    let is_part = |letter: char| letter.is_ascii_digit() || ['.', ','].contains(&letter);
    let mut places = Vec::new();
    let mut start = 0;
    for part in text.split(|letter: char| !is_part(letter)) {
        let first = part.find(|letter: char| letter.is_ascii_digit());
        let last = part.rfind(|letter: char| letter.is_ascii_digit());
        if let (Some(first), Some(last)) = (first, last) {
            places.push(start + first..start + last + 1);
        }
        let end = start + part.len();
        start = end + text[end..].chars().next().map_or(0, char::len_utf8);
    }
    places
}

fn has_cents(currency: &str) -> bool {
    get_currency_decimals(currency) > 0
}

fn split_price(price: i64, currency: &str) -> (i64, i64) {
    if has_cents(currency) {
        return (price / CENTS, price % CENTS);
    }
    (price, 0)
}

fn build_price_number(price: i64, currency: &str) -> String {
    let (whole, cents) = split_price(price, currency);
    build_number(&format!("{whole}.{cents:02}"))
}

pub fn has_money(text: &str) -> bool {
    let mut places = list_number_places(text).into_iter();
    places.any(|place| is_near_money(text, &place, ""))
}

fn is_near_money(text: &str, place: &Range<usize>, currency: &str) -> bool {
    let before = text[..place.start].to_lowercase();
    let after = text[place.end..].to_lowercase();
    let code = currency.to_lowercase();
    let mut words = MONEY_WORDS.into_iter().chain([code.as_str()]);
    let (before, after) = (before.trim_end(), after.trim_start());
    words.any(|word| !word.is_empty() && (before.ends_with(word) || after.starts_with(word)))
}

fn list_price_places(text: &str, (price, currency): (i64, &str)) -> Vec<Range<usize>> {
    let number = build_price_number(price, currency);
    let places = list_number_places(text).into_iter();
    places
        .filter(|place| build_number(&text[place.clone()]) == number)
        .collect()
}

pub fn has_price(text: &str, price: (i64, &str)) -> bool {
    !list_price_places(text, price).is_empty()
}

fn split_groups(digits: &str, sign: char) -> String {
    let mut text = String::new();
    for (position, digit) in digits.chars().enumerate() {
        if position > 0 && (digits.len() - position).is_multiple_of(GROUP_SIZE) {
            text.push(sign);
        }
        text.push(digit);
    }
    text
}

fn format_like(old: &str, change: PriceChange) -> String {
    let (whole, cents) = split_price(change.new, change.currency);
    let is_cents = |(_, end): &(&str, &str)| end.len() == 2 && has_cents(change.currency);
    let old_cents = old.rsplit_once(['.', ',']).filter(is_cents);
    let old_whole = old_cents.map_or(old, |(start, _)| start);
    let group = old_whole.chars().find(|letter| !letter.is_ascii_digit());
    let old_sign = old_cents.and_then(|(start, _)| old[start.len()..].chars().next());
    let sign = old_sign.unwrap_or(match (group, change.language) {
        (Some('.'), _) => ',',
        (Some(_), _) | (None, ENGLISH) => '.',
        _ => ',',
    });
    let digits = whole.to_string();
    let digits = group.map_or_else(|| digits.clone(), |group| split_groups(&digits, group));
    if cents == 0 && old_cents.is_none() {
        return digits;
    }
    format!("{digits}{sign}{cents:02}")
}

pub fn replace_price(text: &str, change: PriceChange) -> Option<String> {
    let places = list_price_places(text, (change.old, change.currency));
    let is_money = |place: &Range<usize>| is_near_money(text, place, change.currency);
    let places: Vec<Range<usize>> = places.into_iter().filter(is_money).collect();
    let mut new = text.to_string();
    for place in places.iter().rev() {
        new.replace_range(place.clone(), &format_like(&text[place.clone()], change));
    }
    (!places.is_empty()).then_some(new)
}

#[cfg(test)]
#[path = "price_text_tests.rs"]
mod tests;
