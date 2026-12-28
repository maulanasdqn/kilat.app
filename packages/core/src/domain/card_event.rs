use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::email_words::EmailWords;
use super::error::DomainError;
use super::port::Result;
use super::project_card::CardFields;

pub const MOST_EVENTS: i64 = 1_000;
const LONGEST_NOTE: usize = 2_000;
const QUIET_FIELDS: [&str; 2] = ["website", "shop_id"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SentEmail {
    pub turn: i64,
    pub address: String,
    #[serde(flatten)]
    pub words: EmailWords,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CardStep {
    Note { text: String },
    Added { status: String },
    Moved { from: String, to: String },
    Changed { fields: Vec<String> },
    Emailed(SentEmail),
    SaidNo { address: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct CardEvent {
    pub id: Uuid,
    pub card_id: Uuid,
    #[serde(default)]
    pub person_id: Option<Uuid>,
    #[serde(flatten)]
    pub step: CardStep,
    pub created_at: DateTime<Utc>,
}

impl CardStep {
    pub fn build_note(text: &str) -> Result<Self> {
        let text = text.trim();
        if text.is_empty() {
            return Err(DomainError::InvalidInput("Write a note.".to_string()));
        }
        if text.chars().count() > LONGEST_NOTE {
            let text = format!("The note is too long. Write up to {LONGEST_NOTE} characters.");
            return Err(DomainError::InvalidInput(text));
        }
        let text = text.to_string();
        Ok(Self::Note { text })
    }

    #[must_use]
    pub fn build_change(old: &CardFields, new: &CardFields) -> Option<Self> {
        let (old, new) = (serde_json::json!(old), serde_json::json!(new));
        let names = new.as_object()?.iter();
        let changed = names.filter(|(name, value)| old.get(name.as_str()) != Some(*value));
        let fields = changed.map(|(name, _)| name.clone());
        let fields: Vec<String> = fields
            .filter(|name| !QUIET_FIELDS.contains(&name.as_str()))
            .collect();
        (!fields.is_empty()).then_some(Self::Changed { fields })
    }
}

impl CardEvent {
    #[must_use]
    pub fn build((card_id, person_id): (Uuid, Option<Uuid>), step: CardStep) -> Self {
        Self {
            id: Uuid::new_v4(),
            card_id,
            person_id,
            step,
            created_at: Utc::now(),
        }
    }

    pub fn is_note(&self) -> bool {
        matches!(self.step, CardStep::Note { .. })
    }
}

#[async_trait]
pub trait CardEventRepository: Send + Sync {
    async fn add_event(&self, event: &CardEvent) -> Result<bool>;
    async fn list_events(&self, card_id: Uuid) -> Result<Vec<CardEvent>>;
    async fn delete_note(&self, pair: (Uuid, Uuid), person_id: Uuid) -> Result<bool>;
}

#[cfg(test)]
#[path = "card_event_tests.rs"]
mod tests;
