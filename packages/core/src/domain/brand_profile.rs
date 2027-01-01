use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::ad_fit::HiddenAd;
use super::brand_facts::BrandFacts;
use super::brand_subject::{BrandSubject, SubjectWords};
use super::brand_voice::SavedVoice;
use super::daily_search::WatchedBrand;
use super::error::DomainError;
use super::left_out::{build_left_out, validate_left_out};
use super::port::Result;
use super::post_language::BrandWriting;
use super::post_picture::PostPicture;
use super::product_type::MAX_PRODUCT_TYPES;
use super::site_read::SiteRead;
use super::yes_rule::YesRule;

const MAX_NAME: usize = 80;
const MAX_OFFER: usize = 300;
const MAX_TONE: usize = 120;
const MAX_OWN_WORDS: usize = 9;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SetupStep {
    #[default]
    Start,
    Check,
    Rivals,
    Done,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct BrandDetails {
    pub step: SetupStep,
    pub name: String,
    pub website: Option<String>,
    pub offer: String,
    pub buyers: String,
    pub language: Option<String>,
    pub tone: String,
    pub logo_url: Option<String>,
    pub colors: Vec<String>,
    pub product_types: Vec<String>,
    pub own_words: Vec<String>,
    pub left_out: Vec<String>,
    pub facts: BrandFacts,
    pub is_service: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrandProfile {
    #[serde(flatten)]
    pub details: BrandDetails,
    pub countries: Vec<String>,
    pub ship_countries: Vec<String>,
    pub site_reads: i64,
    pub ad_searches: i64,
    pub voice: Option<SavedVoice>,
    pub subject: BrandSubject,
    pub site_read: Option<SiteRead>,
    pub opened_at: Option<DateTime<Utc>>,
    pub time_zone: Option<String>,
    pub yes_rule: YesRule,
    pub writing: Option<BrandWriting>,
}

#[async_trait]
pub trait BrandRepository: Send + Sync {
    async fn find_brand(&self, workspace_id: Uuid) -> Result<BrandProfile>;
    async fn save_countries(&self, workspace_id: Uuid, countries: &[String]) -> Result<()>;
    async fn save_ship_countries(&self, workspace_id: Uuid, codes: &[String]) -> Result<()>;
    async fn save_details(&self, workspace_id: Uuid, details: &BrandDetails) -> Result<()>;
    async fn save_writing(&self, workspace_id: Uuid, writing: &BrandWriting) -> Result<()>;
    async fn add_site_read(&self, workspace_id: Uuid) -> Result<()>;
    async fn save_site_read(&self, workspace_id: Uuid, read: Option<&SiteRead>) -> Result<()>;
    async fn add_ad_search(&self, workspace_id: Uuid) -> Result<()>;
    async fn save_voice(&self, workspace_id: Uuid, voice: &SavedVoice) -> Result<()>;
    async fn save_subject(&self, workspace_id: Uuid, words: &SubjectWords) -> Result<()>;
    async fn save_site_pictures(&self, workspace_id: Uuid, rows: &[PostPicture]) -> Result<()>;
    async fn save_subject_picture(&self, workspace_id: Uuid, key: &str) -> Result<()>;
    async fn list_hidden_ads(&self, workspace_id: Uuid) -> Result<Vec<HiddenAd>>;
    async fn save_hidden_ad(&self, workspace_id: Uuid, ad: &HiddenAd) -> Result<()>;
    async fn list_followed_names(&self, workspace_id: Uuid) -> Result<Vec<String>>;
    async fn save_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()>;
    async fn delete_followed_name(&self, workspace_id: Uuid, name: &str) -> Result<()>;
    async fn list_all_wishes(&self, since: DateTime<Utc>) -> Result<Vec<String>>;
    async fn list_wishes(&self, workspace_id: Uuid) -> Result<Vec<String>>;
    async fn save_wish(&self, workspace_id: Uuid, domain: &str) -> Result<()>;
    async fn delete_wish(&self, workspace_id: Uuid, domain: &str) -> Result<()>;
    async fn save_time_zone(&self, workspace_id: Uuid, name: &str) -> Result<()>;
    async fn save_yes_rule(&self, workspace_id: Uuid, rule: YesRule) -> Result<()>;
    async fn save_visit(&self, workspace_id: Uuid) -> Result<()>;
    async fn find_watched(&self, workspace_id: Uuid) -> Result<WatchedBrand>;
    async fn list_watched(&self, since: DateTime<Utc>) -> Result<Vec<WatchedBrand>>;
}

pub fn format_long_text(text: &str, max: usize) -> String {
    let lines = text.lines().map(|line| {
        let words: Vec<&str> = line.split_whitespace().collect();
        words.join(" ")
    });
    let mut kept: Vec<String> = Vec::new();
    for line in lines {
        let is_double = line.is_empty() && kept.last().is_none_or(String::is_empty);
        if !is_double {
            kept.push(line);
        }
    }
    let text: String = kept.join("\n").chars().take(max).collect();
    text.trim().to_string()
}

pub fn format_short_text(text: &str, limit: usize) -> String {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= limit {
        return words;
    }
    let cut: String = words.chars().take(limit).collect();
    let end = cut.rfind(' ').unwrap_or(cut.len());
    cut[..end]
        .trim_end_matches([',', ';', ':', '-'])
        .to_string()
}

fn build_short_list(words: &[String]) -> Vec<String> {
    let words = words.iter().take(MAX_OWN_WORDS);
    let words = words.map(|word| format_short_text(word, MAX_NAME));
    words.filter(|word| !word.is_empty()).collect()
}

impl BrandDetails {
    #[must_use]
    pub fn build_clean(self) -> Self {
        let types = self
            .product_types
            .iter()
            .map(|name| format_short_text(name, MAX_NAME));
        let mut product_types: Vec<String> = Vec::new();
        for name in types.filter(|name| !name.is_empty()) {
            if !product_types.contains(&name) && product_types.len() < MAX_PRODUCT_TYPES {
                product_types.push(name);
            }
        }
        Self {
            name: format_short_text(&self.name, MAX_NAME),
            offer: format_short_text(&self.offer, MAX_OFFER),
            buyers: format_short_text(&self.buyers, MAX_OFFER),
            tone: format_short_text(&self.tone, MAX_TONE),
            product_types,
            own_words: build_short_list(&self.own_words),
            left_out: build_left_out(&self.left_out),
            facts: self.facts.build_clean(),
            ..self
        }
    }

    pub fn validate_full(&self) -> Result<()> {
        validate_left_out(&self.left_out)?;
        self.facts.validate()?;
        let is_early = matches!(self.step, SetupStep::Start | SetupStep::Check);
        let missing = if is_early {
            None
        } else if self.name.is_empty() {
            Some("Write the name of your brand.")
        } else if self.offer.is_empty() {
            Some("Write what you sell.")
        } else if self.product_types.is_empty() {
            Some("Pick the type of product that you sell.")
        } else {
            None
        };
        missing.map_or(Ok(()), |text| {
            Err(DomainError::InvalidInput(text.to_string()))
        })
    }
}

#[cfg(test)]
#[path = "brand_profile_tests.rs"]
mod tests;
