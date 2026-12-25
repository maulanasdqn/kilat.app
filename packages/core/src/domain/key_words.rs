use std::collections::HashSet;
use std::sync::OnceLock;

use super::post_check::list_words;
use super::product_type::build_word;

const SMALL_ROWS: &str = include_str!("small_words.tsv");
const SHORTEST_KEY: usize = 3;
const SHORTEST_INNER: usize = 5;

fn list_small_words() -> &'static HashSet<String> {
    static WORDS: OnceLock<HashSet<String>> = OnceLock::new();
    WORDS.get_or_init(|| {
        let rows = SMALL_ROWS.lines().filter_map(|row| row.split_once('\t'));
        rows.flat_map(|(_, words)| list_words(words)).collect()
    })
}

fn is_key_word(word: &str) -> bool {
    let has_number = word.chars().any(char::is_numeric);
    has_number || (word.chars().count() >= SHORTEST_KEY && !list_small_words().contains(word))
}

pub fn list_word_pairs(text: &str) -> Vec<(String, String)> {
    let words = list_words(text).into_iter();
    let words = words.filter(|word| is_key_word(word));
    words.map(|word| (build_word(&word), word)).collect()
}

pub fn list_key_words(text: &str) -> Vec<String> {
    let pairs = list_word_pairs(text).into_iter();
    pairs.map(|(key, _)| key).collect()
}

pub fn count_key_matches(title: &str, words: &[String]) -> usize {
    let title = list_key_words(title);
    let has_word = |word: &&String| {
        let is_long = word.chars().count() >= SHORTEST_INNER;
        let mut others = title.iter();
        others.any(|other| other == *word || (is_long && other.contains(word.as_str())))
    };
    words.iter().filter(has_word).count()
}

pub fn has_most_words(sentence: &str, text: &str) -> bool {
    let words: HashSet<String> = list_key_words(sentence).into_iter().collect();
    let known = list_key_words(text);
    let shared = words.iter().filter(|word| known.contains(word)).count();
    shared * 2 > words.len()
}

#[cfg(test)]
#[path = "key_words_tests.rs"]
mod tests;
