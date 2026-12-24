use super::product_type::find_type_name;

const WORD_ROWS: &str = include_str!("search_words.tsv");
const MAX_WORDS: usize = 3;
const LANGUAGES: [&str; 5] = ["de", "fr", "es", "it", "nl"];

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
