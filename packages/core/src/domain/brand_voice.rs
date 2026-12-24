use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use super::brand_profile::{format_short_text, BrandDetails};
use super::brand_site::SiteProfile;
use super::port::Result;

const MAX_WORDS: usize = 120;
const MAX_SITE_LETTERS: usize = 30_000;
const EMPTY_WORDS: [&str; 5] = ["not shown", "unknown", "none", "n/a", "null"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrandVoice {
    pub buyers: String,
    pub tone: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedVoice {
    pub website: String,
    pub voice: BrandVoice,
}

#[async_trait]
pub trait BrandReader: Send + Sync {
    async fn read_voice(&self, site_text: &str) -> Result<BrandVoice>;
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

impl BrandVoice {
    #[must_use]
    pub fn build_clean(&self) -> Self {
        let buyers = build_words(&self.buyers);
        let has_number = buyers.chars().any(|letter| letter.is_ascii_digit());
        Self {
            buyers: if has_number { String::new() } else { buyers },
            tone: build_words(&self.tone),
        }
    }

    #[must_use]
    pub fn build_details(&self, details: BrandDetails) -> BrandDetails {
        BrandDetails {
            buyers: self.buyers.clone(),
            tone: self.tone.clone(),
            ..details
        }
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
