use serde::Deserialize;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;
use crate::api::post_types::PostWords;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PlaceWords {
    pub place: PostPlace,
    pub words: PostWords,
}

impl Post {
    pub fn find_place_words(&self, place: PostPlace) -> Option<&PostWords> {
        let mut rows = self.place_words.iter();
        rows.find(|row| row.place == place).map(|row| &row.words)
    }

    pub fn build_place_text(&self, place: PostPlace) -> String {
        match self.find_place_words(place) {
            Some(words) => words.build_text(),
            None if place == PostPlace::X => self.build_sent_text(),
            None => self.words.build_text(),
        }
    }
}
