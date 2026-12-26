use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::format_short_text;
use super::buyer_question::QuestionTopic;
use super::error::DomainError;
use super::key_words::{count_key_matches, list_key_words};
use super::port::Result;
use super::source_search::build_search_word;

pub const MOST_OWN_TOPICS: usize = 10;
const LONGEST_TEXT: usize = 100;
const TEXT_EMPTY: &str = "Write what you want to know.";
const COUNTRY_EMPTY: &str = "Choose where your buyers live first.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnTopic {
    pub text: String,
    #[serde(flatten)]
    pub topic: QuestionTopic,
    #[serde(default)]
    pub product: Option<String>,
}

fn find_product(text: &str, (country, topics): (&str, &[QuestionTopic])) -> Option<String> {
    let words = list_key_words(text);
    let topics = topics.iter().rev().filter(|topic| topic.country == country);
    let nearest = topics.max_by_key(|topic| count_key_matches(&topic.word, &words));
    nearest.map(|topic| topic.word.clone())
}

fn build_own_word(text: &str, product: Option<&str>) -> String {
    let word = build_search_word(text);
    match product {
        Some(product) if !word.contains(&build_search_word(product)) => {
            format!("{word} {}", build_search_word(product))
        }
        _ => word,
    }
}

impl OwnTopic {
    pub fn build(
        text: &str,
        (country, topics): (Option<&String>, &[QuestionTopic]),
    ) -> Result<Self> {
        let text = format_short_text(text, LONGEST_TEXT);
        if !text.chars().any(char::is_alphanumeric) {
            return Err(DomainError::InvalidInput(TEXT_EMPTY.to_string()));
        }
        let country =
            country.ok_or_else(|| DomainError::InvalidInput(COUNTRY_EMPTY.to_string()))?;
        let product = find_product(&text, (country, topics));
        Ok(Self {
            topic: QuestionTopic {
                word: build_own_word(&text, product.as_deref()),
                country: country.clone(),
            },
            text,
            product,
        })
    }
}

#[async_trait]
pub trait OwnQuestionRepository: Send + Sync {
    async fn save_topic(&self, workspace_id: Uuid, topic: &OwnTopic) -> Result<()>;
    async fn list_topics(&self, workspace_id: Uuid) -> Result<Vec<OwnTopic>>;
    async fn delete_old_topics(&self, before: DateTime<Utc>) -> Result<()>;
    async fn hide_text(&self, workspace_id: Uuid, text: &str) -> Result<()>;
    async fn show_text(&self, workspace_id: Uuid, text: &str) -> Result<()>;
    async fn list_hidden(&self, workspace_id: Uuid) -> Result<Vec<String>>;
}

#[cfg(test)]
#[path = "own_question_tests.rs"]
mod tests;
