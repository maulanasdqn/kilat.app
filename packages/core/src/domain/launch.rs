use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

const MAX_SOURCE: usize = 60;
const MAX_LANGUAGE: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchVisitor {
    pub email: String,
    pub key: Uuid,
    pub source: Option<String>,
    pub language: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct LaunchSource {
    pub source: Option<String>,
    pub count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaunchTurn {
    pub now: DateTime<Utc>,
    pub retry_before: DateTime<Utc>,
    pub max_tries: u32,
    pub size: usize,
}

#[async_trait]
pub trait LaunchRepository: Send + Sync {
    async fn save_launch_visitor(&self, visitor: &LaunchVisitor) -> Result<()>;
    async fn list_launch_sources(&self) -> Result<Vec<LaunchSource>>;
    async fn take_launch_emails(&self, turn: LaunchTurn) -> Result<Vec<String>>;
    async fn delete_launch_visitor(&self, email: &str) -> Result<()>;
}

pub fn read_launch_source(text: &str) -> Option<String> {
    let is_plain = |letter: &char| letter.is_alphanumeric() || " ._-".contains(*letter);
    let plain: String = text.chars().filter(is_plain).take(MAX_SOURCE).collect();
    let plain = plain.trim().to_lowercase();
    (!plain.is_empty()).then_some(plain)
}

pub fn read_browser_language(header: &str) -> Option<String> {
    let first = header.split([',', ';']).next()?.trim().to_lowercase();
    let is_tag = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
    let has_letter = first.starts_with(|letter: char| letter.is_ascii_alphabetic());
    let is_valid = has_letter && first.len() <= MAX_LANGUAGE && first.chars().all(is_tag);
    is_valid.then_some(first)
}

#[cfg(test)]
#[path = "launch_tests.rs"]
mod tests;
