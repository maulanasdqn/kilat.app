use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_facts::{list_shown_facts, BrandFacts};
use super::brand_profile::{format_short_text, BrandDetails};
use super::brand_site::SiteProfile;
use super::brand_subject::SubjectWords;
use super::port::Result;
use super::product_type::MAX_PRODUCT_TYPES;

const MAX_WORDS: usize = 120;
const MAX_PRICE: usize = 40;
const PRICE_ENDS: [char; 3] = ['/', '(', ')'];
const MAX_EXAMPLE: usize = 60;
const MAX_WORDS_IN_SEARCH: usize = 4;
const MAX_SITE_LETTERS: usize = 30_000;
const EMPTY_WORDS: [&str; 5] = ["not shown", "unknown", "none", "n/a", "null"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrandVoice {
    pub buyers: String,
    pub tone: String,
    pub search_words: Vec<String>,
    pub price: String,
    pub example: String,
    pub way_to_buy: String,
    pub facts: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedVoice {
    pub website: String,
    pub voice: BrandVoice,
}

#[async_trait]
pub trait BrandReader: Send + Sync {
    async fn read_voice(&self, workspace_id: Uuid, site_text: &str) -> Result<BrandVoice>;
}

fn build_words(text: &str) -> String {
    let words = format_short_text(text, MAX_WORDS);
    let words = words.trim_end_matches('.').trim();
    let lowered = words.to_lowercase();
    let has_link = lowered.contains("://") || lowered.contains("www.") || lowered.contains('@');
    if has_link || EMPTY_WORDS.contains(&lowered.as_str()) {
        return String::new();
    }
    words.to_string()
}

fn build_search_words(words: &[String]) -> Vec<String> {
    let words = words.iter().map(|word| build_words(word));
    let is_short = |word: &String| {
        let count = word.split_whitespace().count();
        (1..=MAX_WORDS_IN_SEARCH).contains(&count)
    };
    let words = words.filter(is_short).map(|word| {
        let mut letters = word.chars();
        let first = letters.next().into_iter().flat_map(char::to_uppercase);
        first.chain(letters).collect()
    });
    words.take(MAX_PRODUCT_TYPES).collect()
}

fn list_amounts(text: &str) -> Vec<&str> {
    let words = text.split(|letter: char| letter.is_whitespace() || PRICE_ENDS.contains(&letter));
    let words = words.map(|word| word.trim_end_matches(['.', ',']));
    let has_digit = |word: &&str| word.chars().any(|letter| letter.is_ascii_digit());
    words.filter(has_digit).collect()
}

fn find_shown_price(price: &str, site_text: &str) -> String {
    let price = format_short_text(price, MAX_PRICE);
    let amounts = list_amounts(&price);
    let shown = list_amounts(site_text);
    if !amounts.is_empty() && amounts.iter().all(|amount| shown.contains(amount)) {
        price
    } else {
        String::new()
    }
}

impl BrandVoice {
    #[must_use]
    pub fn build_clean(&self, site_text: &str) -> Self {
        let buyers = build_words(&self.buyers);
        let has_number = buyers.chars().any(|letter| letter.is_ascii_digit());
        Self {
            buyers: if has_number { String::new() } else { buyers },
            tone: build_words(&self.tone),
            search_words: build_search_words(&self.search_words),
            price: find_shown_price(&self.price, site_text),
            example: format_short_text(&build_words(&self.example), MAX_EXAMPLE),
            way_to_buy: build_words(&self.way_to_buy),
            facts: list_shown_facts(&self.facts, site_text),
        }
    }

    #[must_use]
    pub fn build_details(&self, details: BrandDetails) -> BrandDetails {
        let product_types = if details.product_types.is_empty() {
            self.search_words.clone()
        } else {
            details.product_types
        };
        BrandDetails {
            product_types,
            buyers: self.buyers.clone(),
            tone: self.tone.clone(),
            ..details
        }
    }

    pub fn build_subject(&self) -> SubjectWords {
        SubjectWords {
            text: String::new(),
            price: String::new(),
            example: self.example.clone(),
        }
    }

    #[must_use]
    pub fn build_facts(&self) -> BrandFacts {
        let facts = BrandFacts {
            way_to_buy: self.way_to_buy.clone(),
            price: self.price.clone(),
            others: self.facts.clone(),
            ..BrandFacts::default()
        };
        facts.build_clean()
    }
}

impl SiteProfile {
    pub fn build_public_text(&self) -> String {
        let head = [&self.name, &self.title, &self.description];
        let head = head.into_iter().flatten().map(String::as_str);
        let items = self.items.iter().map(|item| item.title.as_str());
        let lines = head
            .chain(self.texts.iter().map(String::as_str))
            .chain(items);
        let words = lines.flat_map(|line| line.split_whitespace().chain(std::iter::once("\n")));
        let public = words.filter(|word| !word.contains('@'));
        let text = public.collect::<Vec<_>>().join(" ");
        text.chars().take(MAX_SITE_LETTERS).collect()
    }
}

#[cfg(test)]
#[path = "brand_voice_tests.rs"]
mod tests;
