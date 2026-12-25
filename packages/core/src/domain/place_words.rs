use serde::{Deserialize, Serialize};

use super::brand_profile::format_long_text;
use super::error::DomainError;
use super::post::{Post, PostWords, MAX_TEXT};
use super::post_check::list_open_claims;
use super::post_place::PostPlace;
use super::post_port::PostFacts;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PlaceWords {
    pub place: PostPlace,
    pub words: PostWords,
    pub made_from: PostWords,
}

fn format_long(place: PostPlace, (max, count): (usize, usize)) -> String {
    let name = place.get_name();
    format!("{name} takes {max} letters. Your text has {count}.")
}

pub fn validate_length(place: PostPlace, words: &PostWords) -> Result<(), DomainError> {
    let count = words.count_letters();
    match place.find_max_letters() {
        Some(max) if count > max => {
            Err(DomainError::InvalidInput(format_long(place, (max, count))))
        }
        _ => Ok(()),
    }
}

impl PostWords {
    pub fn build_plain(text: &str) -> Self {
        Self {
            text: format_long_text(text, MAX_TEXT),
            ..Self::default()
        }
    }

    pub fn build_text(&self) -> String {
        let parts = self.list_parts().into_iter();
        let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
        parts.join("\n\n")
    }

    pub fn count_letters(&self) -> usize {
        self.build_text().chars().count()
    }
}

impl Post {
    pub fn find_place_words(&self, place: PostPlace) -> Option<&PostWords> {
        let mut rows = self.place_words.iter();
        let found = rows.find(|row| row.place == place && row.made_from == self.words);
        found.map(|row| &row.words)
    }

    #[must_use]
    pub fn build_place_words(mut self, (place, words): (PostPlace, PostWords)) -> Self {
        self.place_words.retain(|row| row.place != place);
        let made_from = self.words.clone();
        self.place_words.push(PlaceWords {
            place,
            words,
            made_from,
        });
        self
    }

    pub fn find_open_sentence(&self, words: &PostWords, facts: &PostFacts) -> Option<String> {
        let mut claims = list_open_claims(self, words, facts).into_iter();
        claims.next().map(|claim| claim.sentence)
    }
}

#[cfg(test)]
#[path = "place_words_tests.rs"]
mod tests;
