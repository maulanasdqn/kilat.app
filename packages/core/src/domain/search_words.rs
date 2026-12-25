use super::country::INDONESIA;
use super::product_type::{find_type_name, find_types};
use super::text_fold::fold_text;

const WORD_ROWS: &str = include_str!("search_words.tsv");
const MAX_WORDS: usize = 3;
const LANGUAGES: [&str; 6] = ["de", "fr", "es", "it", "nl", ENGLISH];
const ENGLISH: &str = "en";

fn list_country_languages(country: &str) -> &'static [&'static str] {
    match country {
        "DE" | "AT" => &["de"],
        "FR" => &["fr"],
        "ES" => &["es"],
        "IT" => &["it"],
        "NL" => &["nl"],
        "BE" => &["nl", "fr"],
        "LU" => &["fr", "de"],
        _ => &[],
    }
}

fn list_words(row: &'static str, language: &str) -> Vec<&'static str> {
    let position = LANGUAGES.iter().position(|code| *code == language);
    let cell = position.and_then(|position| row.split('\t').nth(position + 1));
    cell.map(|cell| cell.split('|').collect())
        .unwrap_or_default()
}

fn list_buyer_languages(country: &str) -> &'static [&'static str] {
    match country {
        "IE" | "MT" => &[ENGLISH],
        INDONESIA => &["id"],
        _ => list_country_languages(country),
    }
}

fn is_part_of(option: &str, other: &str) -> bool {
    let (option, other) = (fold_text(option), fold_text(other));
    let words: Vec<&str> = other.split_whitespace().collect();
    option.split_whitespace().all(|word| words.contains(&word))
}

fn list_near_words<'a>(option: &'a str, options: &'a [String]) -> Vec<&'a str> {
    let mut near = vec![option];
    let mut place = 0;
    while let Some(known) = near.get(place).copied() {
        let is_near = |other: &&String| is_part_of(known, other) || is_part_of(other, known);
        let found = options.iter().filter(is_near).map(String::as_str);
        let found: Vec<&str> = found.filter(|other| !near.contains(other)).collect();
        near.extend(found);
        place += 1;
    }
    near
}

fn list_different_words(options: &[String], room: usize) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for option in options {
        let near = list_near_words(option, options);
        if !words.iter().any(|word| near.contains(&word.as_str())) {
            words.push(option.clone());
        }
    }
    words.truncate(room);
    words
}

fn is_shown(option: &str, own_words: &[String]) -> bool {
    let option = fold_text(option);
    own_words
        .iter()
        .any(|word| fold_text(word).contains(&option))
}

fn list_brand_cell(row: &'static str, language: &str, own_words: &[String]) -> Vec<&'static str> {
    let cells: Vec<Vec<&str>> = LANGUAGES.map(|code| list_words(row, code)).to_vec();
    let is_own = |position: usize| {
        let mut options = cells.iter().filter_map(|cell| cell.get(position));
        options.any(|option| is_shown(option, own_words))
    };
    let words = list_words(row, language);
    let own = words.iter().enumerate();
    let own = own.filter(|(position, _)| is_own(*position));
    let own: Vec<&str> = own.map(|(_, word)| *word).collect();
    if own.is_empty() {
        return words;
    }
    own
}

pub fn list_brand_words(
    product_type: &str,
    country: &str,
    (language, own_words): (&str, &[String]),
) -> Vec<String> {
    let has_type = |word: &&String| find_types(word).contains(&product_type);
    let own_words: Vec<String> = own_words.iter().filter(has_type).cloned().collect();
    let found = list_buyer_languages(country);
    let languages = if found.is_empty() { &[ENGLISH] } else { found };
    let room = MAX_WORDS / languages.len();
    let row = WORD_ROWS
        .lines()
        .find(|row| row.split('\t').next() == Some(product_type));
    let mut words: Vec<String> = Vec::new();
    for code in languages {
        if *code == language && !own_words.is_empty() {
            words.extend(list_different_words(&own_words, room));
        } else if let Some(row) = row {
            let cell = list_brand_cell(row, code, &own_words).into_iter();
            let cell: Vec<String> = cell.map(str::to_string).collect();
            words.extend(list_different_words(&cell, room));
        }
    }
    if words.is_empty() {
        return vec![product_type.to_string()];
    }
    words
}

pub fn list_search_words(product_type: &str, country: &str) -> Vec<String> {
    let known = find_type_name(product_type);
    let mut rows = WORD_ROWS.lines();
    let row = rows.find(|row| row.split('\t').next() == known);
    let languages = list_country_languages(country);
    let room = MAX_WORDS / languages.len().max(1);
    let mut words: Vec<String> = Vec::new();
    for language in languages {
        let found = row.map(|row| list_words(row, language)).unwrap_or_default();
        words.extend(found.into_iter().take(room).map(str::to_string));
    }
    if words.is_empty() {
        return vec![product_type.to_string()];
    }
    words
}

#[cfg(test)]
#[path = "search_words_tests.rs"]
mod tests;
