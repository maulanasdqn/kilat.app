use std::collections::HashSet;

use crate::api::ad_types::Ad;
use crate::views::ad_words::find_ad_text;

const WORD_ROWS: &str = include_str!("language_words.tsv");
const PAGE_LANGUAGE: &str = "en";
const MIN_WORDS: usize = 2;

fn count_words(row: &str, words: &HashSet<String>) -> usize {
    row.split(' ').filter(|word| words.contains(*word)).count()
}

pub fn find_text_language(text: &str) -> Option<&'static str> {
    let words: HashSet<String> = text
        .to_lowercase()
        .split(|letter: char| !letter.is_alphabetic())
        .map(str::to_string)
        .collect();
    let rows = WORD_ROWS.lines().filter_map(|line| line.split_once('\t'));
    let mut counts: Vec<(usize, &str)> = rows
        .map(|(code, row)| (count_words(row, &words), code))
        .collect();
    counts.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
    let [(most, code), (second, _), ..] = counts[..] else {
        return None;
    };
    let is_clear = most >= MIN_WORDS && most > second;
    (is_clear && code != PAGE_LANGUAGE).then_some(code)
}

pub fn find_ad_language(ad: &Ad) -> Option<&'static str> {
    find_text_language(&format!("{} {}", ad.title, find_ad_text(ad)))
}

#[cfg(test)]
#[path = "text_language_tests.rs"]
mod tests;
