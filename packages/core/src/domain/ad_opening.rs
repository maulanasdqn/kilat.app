use std::collections::HashSet;
use std::sync::OnceLock;

use serde::Serialize;

use super::marketing::AdDraft;
use super::post_check::list_words;
use super::post_lesson::QUESTION_SIGNS;
use super::price_text::has_money;
use super::source_search::GOOGLE_SOURCE;

const OPENING_ROWS: &str = include_str!("opening_words.tsv");
const PERSON: &str = "person";
const OFFER: &str = "offer";
const PHRASE: &str = "phrase";
const QUOTES: [char; 7] = [
    '"', '\u{201c}', '\u{201e}', '\u{ab}', '\u{201d}', '\u{300c}', '\u{201f}',
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdOpening {
    Person,
    Offer,
    Question,
    Number,
}

impl AdOpening {
    pub const ALL: [Self; 4] = [Self::Offer, Self::Person, Self::Question, Self::Number];
}

struct OpeningWords {
    person: HashSet<String>,
    offer: HashSet<String>,
    phrases: Vec<String>,
}

fn read_group(group: &str) -> HashSet<String> {
    let rows = OPENING_ROWS.lines().filter_map(|row| row.split_once('\t'));
    let rows = rows.filter(|(name, _)| *name == group);
    rows.flat_map(|(_, words)| list_words(words)).collect()
}

fn list_phrases() -> Vec<String> {
    let rows = OPENING_ROWS.lines().filter_map(|row| row.split_once('\t'));
    let rows = rows.filter(|(name, _)| *name == PHRASE);
    rows.map(|(_, words)| format!(" {words} ")).collect()
}

impl OpeningWords {
    fn has_offer(&self, words: &[String]) -> bool {
        let line = format!(" {} ", words.join(" "));
        words.iter().any(|word| self.offer.contains(word))
            || self.phrases.iter().any(|phrase| line.contains(phrase))
    }
}

fn list_opening_words() -> &'static OpeningWords {
    static WORDS: OnceLock<OpeningWords> = OnceLock::new();
    WORDS.get_or_init(|| OpeningWords {
        person: read_group(PERSON),
        offer: read_group(OFFER),
        phrases: list_phrases(),
    })
}

fn find_first_line(draft: &AdDraft) -> &str {
    let body = draft.body.as_deref().unwrap_or_default();
    let mut lines = body.lines().chain(draft.title.lines()).map(str::trim);
    lines.find(|line| !line.is_empty()).unwrap_or_default()
}

pub fn find_ad_opening(draft: &AdDraft) -> Option<AdOpening> {
    if draft.source == GOOGLE_SOURCE && draft.body.is_none() {
        return None;
    }
    let line = find_first_line(draft);
    let known = list_opening_words();
    let words = list_words(line);
    let is_person = words
        .first()
        .is_some_and(|word| known.person.contains(word));
    if is_person || line.starts_with(QUOTES) {
        return Some(AdOpening::Person);
    }
    if has_money(line) || line.contains('%') || known.has_offer(&words) {
        return Some(AdOpening::Offer);
    }
    if line.contains(QUESTION_SIGNS) {
        return Some(AdOpening::Question);
    }
    line.contains(char::is_numeric).then_some(AdOpening::Number)
}

#[cfg(test)]
#[path = "ad_opening_tests.rs"]
mod tests;
