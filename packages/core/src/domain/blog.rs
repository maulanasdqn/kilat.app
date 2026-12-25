use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::blog_article::Article;
use super::error::DomainError;
use super::port::Result;

pub const START_MINUTES: i64 = 30;
const LONGEST_ADDRESS: usize = 300;
const MISSING_ADDRESS: &str = "Write the address of your site.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BlogProblem {
    Login,
    Rights,
    Blocked,
    Refused,
    Silent,
    Gone,
    Picture,
    Late,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlogHome {
    pub address: String,
    pub api: String,
    pub approve_page: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct BlogLogin {
    pub user: String,
    pub password: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlogLink {
    pub workspace_id: Uuid,
    pub home: BlogHome,
    pub user: String,
    pub secret: String,
    pub linked_by: Option<Uuid>,
    pub linked_at: DateTime<Utc>,
    #[serde(default)]
    pub is_lost: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlogStart {
    pub key: String,
    pub workspace_id: Uuid,
    pub person_id: Option<Uuid>,
    pub home: BlogHome,
    pub started_at: DateTime<Utc>,
}

#[derive(Clone, Copy)]
pub struct BlogAccess<'a> {
    pub home: &'a BlogHome,
    pub login: &'a BlogLogin,
}

pub type BlogAnswer<T> = std::result::Result<T, BlogProblem>;

#[async_trait]
pub trait BlogSite: Send + Sync {
    async fn find_home(&self, address: &str) -> BlogAnswer<BlogHome>;
    async fn validate_login(&self, access: BlogAccess<'_>) -> BlogAnswer<()>;
    async fn save_draft(&self, access: BlogAccess<'_>, article: &Article) -> BlogAnswer<i64>;
    async fn publish_draft(
        &self,
        access: BlogAccess<'_>,
        draft: (i64, &Article),
    ) -> BlogAnswer<String>;
}

#[async_trait]
pub trait BlogRepository: Send + Sync {
    async fn find_link(&self, workspace_id: Uuid) -> Result<Option<BlogLink>>;
    async fn save_link(&self, link: &BlogLink) -> Result<()>;
    async fn set_link_lost(&self, link: &BlogLink) -> Result<()>;
    async fn delete_link(&self, workspace_id: Uuid) -> Result<()>;
    async fn save_start(&self, start: &BlogStart) -> Result<()>;
    async fn take_start(&self, key: &str) -> Result<Option<BlogStart>>;
}

pub fn parse_address(text: &str) -> std::result::Result<String, DomainError> {
    let text = text.trim();
    let text = text.strip_prefix("http://").unwrap_or(text);
    let text = text.strip_prefix("https://").unwrap_or(text);
    let text = text.split(['?', '#']).next().unwrap_or_default();
    let text = text.split("/wp-admin").next().unwrap_or_default();
    let has_odd_letter = text.chars().any(|letter| {
        letter.is_whitespace() || letter.is_control() || ['@', '\\', '<', '"'].contains(&letter)
    });
    if text.is_empty() || has_odd_letter || text.len() > LONGEST_ADDRESS {
        return Err(DomainError::InvalidInput(MISSING_ADDRESS.to_string()));
    }
    Ok(text.trim_end_matches('/').to_lowercase())
}

impl BlogHome {
    pub fn format_name(&self) -> &str {
        let name = self.address.split("://").last().unwrap_or_default();
        name.strip_prefix("www.").unwrap_or(name)
    }
}

impl BlogStart {
    pub fn is_over(&self, now: DateTime<Utc>) -> bool {
        now - self.started_at > Duration::minutes(START_MINUTES)
    }
}

impl BlogProblem {
    pub fn can_wait(self) -> bool {
        matches!(self, Self::Silent | Self::Gone)
    }

    pub fn format_reason(self) -> &'static str {
        match self {
            Self::Login => "WordPress asks you to log in again.",
            Self::Rights => "Your WordPress user cannot publish posts.",
            Self::Blocked => "Your site blocked this post. Your other posts stay in the plan.",
            Self::Refused | Self::Gone => "WordPress did not take the post.",
            Self::Silent => "Your site did not answer. kilat tried 3 times.",
            Self::Picture => "WordPress did not take the picture.",
            Self::Late => "The time was more than a day ago, so kilat did not post it.",
        }
    }

    pub fn is_login(self) -> bool {
        matches!(self, Self::Login | Self::Rights)
    }
}

#[cfg(test)]
#[path = "blog_tests.rs"]
mod tests;
