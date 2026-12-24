use std::collections::HashMap;
use std::sync::Mutex;

use uuid::Uuid;

use super::advertiser_list::is_word_match;
use super::lock;
use crate::domain::ad_list::AdFilter;
use crate::domain::marketing::Ad;
use crate::domain::text_fold::fold_text;

#[derive(Default)]
pub struct FoundWords {
    words: Mutex<HashMap<Uuid, Vec<String>>>,
}

impl FoundWords {
    pub fn add(&self, ids: &[Uuid], word: &str) {
        let mut words = lock(&self.words);
        for id in ids {
            words.entry(*id).or_default().push(fold_text(word));
        }
    }

    pub fn is_match(&self, ad: &Ad, filter: &AdFilter) -> bool {
        let words = lock(&self.words);
        let found = words.get(&ad.id);
        found.is_some_and(|found| is_word_match(ad, (filter, found)))
    }
}
