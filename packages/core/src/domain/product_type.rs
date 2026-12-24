use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::text_fold::fold_text;

pub const TYPES_VERSION: i64 = 5;
pub const MAX_PRODUCT_TYPES: usize = 3;
pub(super) const TYPE_ROWS: &str = include_str!("product_types.tsv");
const WORD_END: &str = "[^a-z0-9]";
const SHORTEST_PLURAL: usize = 4;

struct KnownType {
    name: &'static str,
    phrases: Vec<String>,
}

pub(super) fn build_word(word: &str) -> String {
    let is_plural = word.chars().count() >= SHORTEST_PLURAL && word.ends_with('s');
    if is_plural && !word.ends_with("ss") {
        return word.trim_end_matches('s').to_string();
    }
    word.to_string()
}

pub(super) fn build_phrase(text: &str) -> String {
    let lowered = text.to_lowercase();
    let words = lowered.split(|letter: char| !letter.is_alphanumeric());
    let words: Vec<String> = words
        .filter(|word| !word.is_empty())
        .map(build_word)
        .collect();
    format!(" {} ", words.join(" "))
}

fn build_pattern_part(phrase: &str) -> String {
    let phrase = fold_text(phrase);
    let words = phrase.split_whitespace().map(|word| format!("{word}s*"));
    let words: Vec<String> = words.collect();
    words.join(&format!("{WORD_END}+"))
}

fn read_type(row: &'static str) -> Option<KnownType> {
    let (name, phrases) = row.split_once('\t')?;
    Some(KnownType {
        name,
        phrases: phrases.split('|').map(build_phrase).collect(),
    })
}

fn list_types() -> &'static [KnownType] {
    static TYPES: OnceLock<Vec<KnownType>> = OnceLock::new();
    TYPES.get_or_init(|| TYPE_ROWS.lines().filter_map(read_type).collect())
}

pub fn build_search_phrase(name: &str) -> String {
    build_phrase(name).trim().to_string()
}

pub fn find_types(text: &str) -> Vec<&'static str> {
    let text = build_phrase(text);
    let is_in_text = |known: &&KnownType| known.phrases.iter().any(|phrase| text.contains(phrase));
    let found = list_types().iter().filter(is_in_text);
    found.map(|known| known.name).collect()
}

pub fn list_type_names() -> Vec<&'static str> {
    list_types().iter().map(|known| known.name).collect()
}

pub fn find_type_name(name: &str) -> Option<&'static str> {
    let phrase = build_phrase(name);
    let mut types = list_types().iter();
    types
        .find(|known| build_phrase(known.name) == phrase)
        .map(|known| known.name)
}

pub fn build_top_types<'a>(texts: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for name in texts.flat_map(find_types) {
        *counts.entry(name).or_default() += 1;
    }
    let mut ranked: Vec<(&str, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let top = ranked.into_iter().take(MAX_PRODUCT_TYPES);
    top.map(|(name, _)| name.to_string()).collect()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypeMatcher {
    pub known: Vec<String>,
    pub custom: Vec<String>,
}

impl TypeMatcher {
    pub fn build(names: &[String]) -> Self {
        let mut matcher = Self::default();
        for name in names {
            match find_type_name(name) {
                Some(known) => matcher.known.push(known.to_string()),
                None => matcher.custom.push(name.trim().to_lowercase()),
            }
        }
        matcher
    }

    pub fn is_empty(&self) -> bool {
        self.known.is_empty() && self.custom.is_empty()
    }

    pub fn list_niches(&self) -> Vec<String> {
        let mut niches = Vec::new();
        for name in self.known.iter().chain(&self.custom) {
            let name = name.to_lowercase();
            let words: Vec<&str> = name.split_whitespace().collect();
            niches.extend((1..=words.len()).map(|count| words[..count].join(" ")));
        }
        niches
    }

    pub fn build_pattern(&self) -> Option<String> {
        let rows = list_types().iter();
        let chosen = rows.filter(|row| self.known.iter().any(|name| name == row.name));
        let phrases =
            chosen.flat_map(|row| row.phrases.iter().map(|text| build_pattern_part(text)));
        let custom = self.custom.iter();
        let custom = custom.map(|name| build_pattern_part(&build_phrase(name)));
        let mut parts: Vec<String> = phrases.chain(custom).collect();
        parts.retain(|part| !part.is_empty());
        let has_parts = !parts.is_empty();
        has_parts.then(|| format!("(^|{WORD_END})({})($|{WORD_END})", parts.join("|")))
    }

    pub fn find_match(&self, text: &str) -> Option<String> {
        let found = find_types(text);
        let known = self
            .known
            .iter()
            .find(|name| found.contains(&name.as_str()));
        let text = build_phrase(text);
        let is_in_text = |name: &&String| text.contains(&build_phrase(name));
        known
            .or_else(|| self.custom.iter().find(is_in_text))
            .cloned()
    }
}

#[cfg(test)]
#[path = "product_type_tests.rs"]
mod tests;
