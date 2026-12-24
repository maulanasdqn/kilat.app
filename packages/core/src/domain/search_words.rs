use super::product_type::find_type_name;

const WORD_ROWS: &str = include_str!("search_words.tsv");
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

fn find_word(row: &'static str, language: &str) -> Option<&'static str> {
    let position = LANGUAGES.iter().position(|code| *code == language)?;
    row.split('\t').nth(position + 1)
}

pub fn list_search_words(product_type: &str, country: &str) -> Vec<String> {
    let known = find_type_name(product_type);
    let mut rows = WORD_ROWS.lines();
    let row = rows.find(|row| row.split('\t').next() == known);
    let languages = list_country_languages(country).iter();
    let found = languages.filter_map(|language| find_word(row?, language));
    let words: Vec<String> = found.map(str::to_string).collect();
    if words.is_empty() {
        return vec![product_type.to_string()];
    }
    words
}

#[cfg(test)]
#[path = "search_words_tests.rs"]
mod tests;
