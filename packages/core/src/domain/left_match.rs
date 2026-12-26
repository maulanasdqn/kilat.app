use super::brand_profile::BrandProfile;
use super::post_check::list_words;
use super::post_language::find_post_language;
use super::product_type::build_word;

const ENDING_LANGUAGES: [(&str, &str); 5] = [
    ("de", "German"),
    ("nl", "Dutch"),
    ("fr", "French"),
    ("es", "Spanish"),
    ("it", "Italian"),
];
const LAST_VOWELS: [char; 3] = ['a', 'e', 'o'];
const SHORTEST_STEM: usize = 5;
const LONGEST_ENDING: usize = 3;

#[derive(Debug, Clone, Copy)]
pub struct LeftOut<'a> {
    parts: &'a [String],
    has_endings: bool,
}

pub(super) fn list_keys(text: &str) -> Vec<String> {
    list_words(text)
        .iter()
        .map(|word| build_word(word))
        .collect()
}

fn has_ending(word: &str, listed: &str) -> bool {
    let is_long = |stem: &str| stem.chars().count() >= SHORTEST_STEM;
    let short = listed
        .strip_suffix(LAST_VOWELS)
        .filter(|stem| is_long(stem));
    let stem = short.unwrap_or(listed);
    let ending = word.strip_prefix(stem).filter(|_| is_long(stem));
    ending.is_some_and(|ending| {
        ending.chars().count() <= LONGEST_ENDING && ending.chars().all(char::is_alphabetic)
    })
}

impl BrandProfile {
    pub fn build_left_out(&self) -> LeftOut<'_> {
        let language = self.details.language.as_deref();
        let language = find_post_language(&self.countries, language);
        LeftOut::build(&self.details.left_out, language)
    }
}

impl<'a> LeftOut<'a> {
    pub fn build(parts: &'a [String], language: &str) -> Self {
        let mut languages = ENDING_LANGUAGES.iter();
        Self {
            parts,
            has_endings: languages.any(|(code, name)| [*code, *name].contains(&language)),
        }
    }

    fn has_part(self, text: &[String], part: &str) -> bool {
        let part = list_keys(part);
        let is_same = |(word, listed): (&String, &String)| {
            word == listed || self.has_endings && has_ending(word, listed)
        };
        let mut runs = text.windows(part.len().max(1));
        !part.is_empty() && runs.any(|run| run.iter().zip(&part).all(is_same))
    }

    pub fn find_in(self, text: &str) -> Vec<String> {
        let text = list_keys(text);
        let found = self.parts.iter().filter(|part| self.has_part(&text, part));
        found.cloned().collect()
    }

    pub fn is_in(self, text: &str) -> bool {
        !self.find_in(text).is_empty()
    }
}

#[cfg(test)]
#[path = "left_match_tests.rs"]
mod tests;
