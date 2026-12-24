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
            words.extend(own_words.iter().take(room).cloned());
        } else if let Some(row) = row {
            let cell = list_brand_cell(row, code, &own_words).into_iter();
            words.extend(cell.take(room).map(str::to_string));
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
