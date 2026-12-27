use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::DomainError;
use super::port::Result;

const TEMPLATE_STATUSES: &str = include_str!("project_statuses.tsv");
const LONGEST_NAME: usize = 60;
const SHORTEST_CODE: usize = 2;
const LONGEST_CODE: usize = 5;
const EURO_COUNTRIES: [&str; 20] = [
    "AT", "BE", "CY", "DE", "EE", "ES", "FI", "FR", "GR", "HR", "IE", "IT", "LT", "LU", "LV", "MT",
    "NL", "PT", "SI", "SK",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProjectTemplate {
    Development,
    Sales,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StatusType {
    Waiting,
    Active,
    Done,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProjectColor {
    Gray,
    Blue,
    Purple,
    Yellow,
    Red,
    Green,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ProjectStatus {
    pub id: Uuid,
    pub name: String,
    pub color: ProjectColor,
    pub status_type: StatusType,
    pub is_fixed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ProjectLabel {
    pub id: Uuid,
    pub name: String,
    pub color: ProjectColor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub short_name: String,
    pub template: ProjectTemplate,
    pub currency: String,
    pub statuses: Vec<ProjectStatus>,
    #[serde(default)]
    pub labels: Vec<ProjectLabel>,
    #[serde(default)]
    pub version: i64,
    #[serde(default)]
    pub archived_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
pub struct ProjectDraft {
    pub name: String,
    pub short_name: String,
    pub template: ProjectTemplate,
}

#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
pub struct PartDraft {
    pub name: String,
    pub color: ProjectColor,
}

fn read_word<T: serde::de::DeserializeOwned>(word: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::from(word)).ok()
}

fn read_status(row: &str, template: ProjectTemplate) -> Option<ProjectStatus> {
    let mut parts = row.split('\t');
    let is_wanted = read_word(parts.next()?) == Some(template);
    let name = parts.next()?.to_string();
    let status_type = read_word(parts.next()?)?;
    let color = read_word(parts.next()?)?;
    is_wanted.then(|| ProjectStatus {
        id: Uuid::new_v4(),
        name,
        color,
        status_type,
        is_fixed: true,
    })
}

pub fn read_project_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > LONGEST_NAME {
        let text = format!("Write a name of 1 to {LONGEST_NAME} characters.");
        return Err(DomainError::InvalidInput(text));
    }
    Ok(name.to_string())
}

fn read_short_name(text: &str) -> Result<String> {
    let text = text.trim().to_uppercase();
    let is_short = (SHORTEST_CODE..=LONGEST_CODE).contains(&text.len());
    if !is_short || !text.chars().all(|sign| sign.is_ascii_alphanumeric()) {
        let text = "Write a short name of 2 to 5 letters or numbers, such as SAL.";
        return Err(DomainError::InvalidInput(text.to_string()));
    }
    Ok(text)
}

pub fn find_currency(countries: &[String]) -> &'static str {
    match countries.first().map(String::as_str) {
        Some("GB") => "GBP",
        Some(code) if EURO_COUNTRIES.contains(&code) => "EUR",
        _ => "USD",
    }
}

impl StatusType {
    #[must_use]
    pub fn is_open(self) -> bool {
        matches!(self, Self::Waiting | Self::Active)
    }
}

impl ProjectDraft {
    pub fn build_project(&self, currency: &str, now: DateTime<Utc>) -> Result<Project> {
        let rows = TEMPLATE_STATUSES.lines();
        Ok(Project {
            id: Uuid::new_v4(),
            name: read_project_name(&self.name)?,
            short_name: read_short_name(&self.short_name)?,
            template: self.template,
            currency: currency.to_string(),
            statuses: rows
                .filter_map(|row| read_status(row, self.template))
                .collect(),
            labels: Vec::new(),
            version: 1,
            archived_at: None,
            created_at: now,
        })
    }
}

#[cfg(test)]
#[path = "project_tests.rs"]
mod tests;
