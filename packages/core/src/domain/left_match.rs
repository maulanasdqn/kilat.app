use super::brand_profile::BrandProfile;
use super::post_check::list_words;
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

fn list_whole_words(text: &str) -> Vec<String> {
    list_words(text)
        .iter()
        .map(|word| word.to_lowercase())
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
        LeftOut::build(&self.details.left_out, self.find_writing_name())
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

    fn has_part(self, (keys, words): (&[String], &[String]), part: &str) -> bool {
        let (part_keys, part_words) = (list_keys(part), list_whole_words(part));
        let count = part_keys.len();
        let is_same = |start: usize, place: usize| {
            let (key, word) = (&keys[start + place], &words[start + place]);
            let (listed_key, listed_word) = (&part_keys[place], &part_words[place]);
            key == listed_key
                || self.has_endings
                    && (has_ending(key, listed_key) || has_ending(word, listed_word))
        };
        let mut starts = 0..=keys.len().saturating_sub(count);
        count > 0
            && keys.len() >= count
            && starts.any(|start| (0..count).all(|place| is_same(start, place)))
    }

    pub fn find_in(self, text: &str) -> Vec<String> {
        let (keys, words) = (list_keys(text), list_whole_words(text));
        let mut found = self.parts.iter();
        let found = found
            .by_ref()
            .filter(|part| self.has_part((&keys, &words), part));
        found.cloned().collect()
    }

    pub fn is_in(self, text: &str) -> bool {
        !self.find_in(text).is_empty()
    }
}

#[cfg(test)]
#[path = "left_match_tests.rs"]
mod tests;
