use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::company_place::read_website;
use super::error::DomainError;
use super::port::Result;
use super::project::Project;

pub const MOST_CARDS: i64 = 2_000;
pub const MOST_SMALLER: usize = 50;
const LONGEST_TITLE: usize = 120;
const LONGEST_TEXT: usize = 5_000;
const LONGEST_CONTACT: usize = 120;
const HIGHEST_VALUE: i64 = 100_000_000_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CardPriority {
    Urgent,
    High,
    Medium,
    Low,
    #[default]
    None,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct CardFields {
    pub title: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub priority: CardPriority,
    #[serde(default)]
    pub label_ids: Vec<Uuid>,
    #[serde(default)]
    pub person_id: Option<Uuid>,
    #[serde(default)]
    pub contact: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub shop_id: Option<Uuid>,
    #[serde(default)]
    pub value: Option<i64>,
    #[serde(default)]
    pub day: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ProjectCard {
    pub id: Uuid,
    pub project_id: Uuid,
    pub number: i64,
    pub status_id: Uuid,
    #[serde(default)]
    pub place: i64,
    #[serde(default)]
    pub main_id: Option<Uuid>,
    #[serde(default)]
    pub old_status_id: Option<Uuid>,
    #[serde(flatten)]
    pub fields: CardFields,
    pub moved_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy)]
pub struct CardSpot {
    pub project_id: Uuid,
    pub status_id: Uuid,
    pub main_id: Option<Uuid>,
}

impl CardSpot {
    #[must_use]
    pub fn build((project_id, status_id): (Uuid, Uuid)) -> Self {
        Self {
            project_id,
            status_id,
            main_id: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CardMove {
    pub card_id: Uuid,
    pub status_id: Uuid,
    pub place: usize,
}

#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
#[serde(transparent)]
pub struct CardChange(pub serde_json::Map<String, serde_json::Value>);

fn read_text(text: &str, (name, longest): (&str, usize)) -> Result<String> {
    let text = text.trim();
    if text.chars().count() > longest {
        let text = format!("The {name} is too long. Write up to {longest} characters.");
        return Err(DomainError::InvalidInput(text));
    }
    Ok(text.to_string())
}

fn read_email(text: &str) -> Result<String> {
    let text = read_text(text, ("email address", LONGEST_CONTACT))?;
    let has_parts = text.split_once('@').is_some_and(|(name, host)| {
        !name.is_empty() && host.contains('.') && !host.contains('@') && !host.ends_with('.')
    });
    let is_plain = !text.contains(|sign: char| sign.is_whitespace() || "<>?&,;\"".contains(sign));
    if text.is_empty() || (has_parts && is_plain) {
        return Ok(text);
    }
    let text = "Write an email address, such as kitchen@example.com.";
    Err(DomainError::InvalidInput(text.to_string()))
}

impl CardFields {
    pub fn build_changed(&self, change: &CardChange) -> Result<Self> {
        let mut row = serde_json::json!(self);
        if let Some(fields) = row.as_object_mut() {
            fields.extend(change.0.clone());
        }
        let row: Self = serde_json::from_value(row)
            .map_err(|error| DomainError::InvalidInput(error.to_string()))?;
        let is_old = row.email != self.email && !change.0.contains_key("website");
        let website = row.website.filter(|website| !is_old || !website.is_empty());
        Ok(Self { website, ..row })
    }

    #[must_use]
    pub fn build_change(&self, change: &CardChange) -> CardChange {
        let row = serde_json::json!(self);
        let fields = row.as_object().cloned().unwrap_or_default();
        let fields = fields.into_iter();
        CardChange(
            fields
                .filter(|(name, _)| {
                    let has_email = name == "website" && change.0.contains_key("email");
                    has_email || change.0.contains_key(name)
                })
                .collect(),
        )
    }

    pub fn build_clean(&self, project: &Project, people: &[Uuid]) -> Result<Self> {
        let title = read_text(&self.title, ("name", LONGEST_TITLE))?;
        if title.is_empty() {
            return Err(DomainError::InvalidInput("Write a name.".to_string()));
        }
        let is_known = |id: &Uuid| project.labels.iter().any(|label| label.id == *id);
        let value = self.value.filter(|value| *value != 0);
        if value.is_some_and(|value| !(0..=HIGHEST_VALUE).contains(&value)) {
            let text = "Write a value from 0 to 1,000,000,000.";
            return Err(DomainError::InvalidInput(text.to_string()));
        }
        let mut label_ids: Vec<Uuid> = Vec::new();
        for id in self.label_ids.iter().filter(|id| is_known(id)) {
            if !label_ids.contains(id) {
                label_ids.push(*id);
            }
        }
        Ok(Self {
            title,
            text: read_text(&self.text, ("text", LONGEST_TEXT))?,
            priority: self.priority,
            label_ids,
            person_id: self.person_id.filter(|id| people.contains(id)),
            contact: read_text(&self.contact, ("contact", LONGEST_CONTACT))?,
            email: read_email(&self.email)?,
            website: self.website.as_deref().map(read_website).transpose()?,
            shop_id: self.shop_id,
            value,
            day: self.day,
        })
    }
}

#[cfg(test)]
#[path = "project_card_tests.rs"]
mod tests;
