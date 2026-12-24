use std::cmp::Reverse;

use super::product_type::{build_phrase, TYPE_ROWS};

const MAX_OWN_WORDS: usize = 3;
const RARE_SHARE: usize = 4;

fn list_type_words(texts: &[String], product_type: &str) -> Vec<String> {
    let mut rows = TYPE_ROWS.lines().filter_map(|row| row.split_once('\t'));
    let Some((_, phrases)) = rows.find(|(name, _)| *name == product_type) else {
        return Vec::new();
    };
    let count = |phrase: &str| {
        let phrase = build_phrase(phrase);
        texts.iter().filter(|text| text.contains(&phrase)).count()
    };
    let counted = phrases.split('|').map(|phrase| (phrase, count(phrase)));
    let mut found: Vec<(&str, usize)> = counted.filter(|(_, count)| *count > 0).collect();
    found.sort_by_key(|(_, count)| Reverse(*count));
    let most = found.first().map_or(0, |(_, count)| *count);
    found.retain(|(_, count)| count * RARE_SHARE >= most);
    let words = found.into_iter().take(MAX_OWN_WORDS);
    words.map(|(phrase, _)| phrase.to_string()).collect()
}

pub fn find_own_words<'a>(
    titles: impl Iterator<Item = &'a str>,
    product_types: &[String],
) -> Vec<String> {
    let texts: Vec<String> = titles.map(build_phrase).collect();
    let types = product_types.iter();
    types
        .flat_map(|name| list_type_words(&texts, name))
        .collect()
}

#[cfg(test)]
#[path = "own_words_tests.rs"]
mod tests;
