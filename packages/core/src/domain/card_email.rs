use async_trait::async_trait;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::email_words::EmailWords;
use super::error::DomainError;
use super::next_email::ClosedAddress;
use super::port::Result;
use super::project_card::ProjectCard;

pub const MOST_FIRST_EMAILS: i64 = 20;
pub const MOST_EMAILS: i64 = 3;
pub const MOST_WRITES: i64 = 5;
pub const FOLLOW_DAYS: i64 = 3;
const LONGEST_SUBJECT: usize = 120;
const LONGEST_TEXT: usize = 3_000;
const LATE_WRITE: &str = "kilat could not write this email. Try again.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EmailState {
    Writing,
    Asking,
    Unread,
    Ready,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct EmailReason {
    pub text: String,
    pub link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastEmail {
    #[serde(flatten)]
    pub words: EmailWords,
    pub sent_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardEmail {
    pub card_id: Uuid,
    pub project_id: Uuid,
    pub writer_id: Option<Uuid>,
    pub address: String,
    pub turn: i64,
    pub state: EmailState,
    #[serde(flatten)]
    pub words: EmailWords,
    #[serde(default)]
    pub is_own: bool,
    #[serde(default)]
    pub own_words: Option<EmailWords>,
    pub reasons: Vec<EmailReason>,
    pub site_text: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub last: Option<LastEmail>,
    pub is_in_us: bool,
    pub writes: i64,
    pub problem: Option<String>,
    pub started_at: DateTime<Utc>,
    pub sent_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmailStart {
    Started,
    Running,
    Full,
    Closed,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct AddressBook {
    pub sent_count: i64,
    pub has_no: bool,
}

#[async_trait]
pub trait CardEmailRepository: Send + Sync {
    async fn find_email(&self, pair: (Uuid, &str)) -> Result<Option<CardEmail>>;
    async fn start_email(&self, workspace_id: Uuid, email: &CardEmail) -> Result<EmailStart>;
    async fn save_email(&self, email: &CardEmail) -> Result<()>;
    async fn save_sent(&self, email: &CardEmail) -> Result<bool>;
    async fn list_emails(&self, pair: (&[Uuid], &[Uuid])) -> Result<Vec<CardEmail>>;
    async fn list_closed(&self, workspace_id: Uuid) -> Result<Vec<ClosedAddress>>;
    async fn load_address(&self, workspace_id: Uuid, address: &str) -> Result<AddressBook>;
    async fn save_no(&self, workspace_id: Uuid, card: &ProjectCard) -> Result<()>;
    async fn find_postal_address(&self, workspace_id: Uuid) -> Result<Option<String>>;
    async fn save_postal_address(&self, workspace_id: Uuid, address: &str) -> Result<()>;
}

#[must_use]
pub fn build_address_key(address: &str) -> String {
    address.trim().to_lowercase()
}

#[must_use]
pub fn find_follow_day(today: NaiveDate) -> NaiveDate {
    today + Duration::days(FOLLOW_DAYS)
}

impl CardEmail {
    #[must_use]
    pub fn build((card, writer_id): (&ProjectCard, Option<Uuid>), turn: i64) -> Self {
        Self {
            card_id: card.id,
            project_id: card.project_id,
            writer_id,
            address: card.fields.email.clone(),
            turn,
            state: EmailState::Writing,
            words: EmailWords::default(),
            is_own: false,
            own_words: None,
            reasons: Vec::new(),
            site_text: None,
            website: None,
            last: None,
            is_in_us: false,
            writes: 0,
            problem: None,
            started_at: Utc::now(),
            sent_at: None,
        }
    }

    #[must_use]
    pub fn build_again(self, writer_id: Option<Uuid>) -> Self {
        let own_words = if self.is_own {
            Some(self.words.clone())
        } else {
            self.own_words
        };
        Self {
            writer_id,
            is_own: false,
            own_words,
            state: EmailState::Writing,
            problem: None,
            started_at: Utc::now(),
            ..self
        }
    }

    #[must_use]
    pub fn build_changed(self, words: EmailWords) -> Self {
        if words == self.words {
            return self;
        }
        Self {
            words,
            is_own: true,
            own_words: None,
            problem: None,
            ..self
        }
    }

    #[must_use]
    pub fn build_failed(self, problem: &str) -> Self {
        Self {
            state: EmailState::Failed,
            problem: Some(problem.to_string()),
            ..self
        }
    }

    #[must_use]
    pub fn build_shown(self, now: DateTime<Utc>) -> Self {
        if self.state == EmailState::Writing && !self.is_running(now) {
            return self.build_failed(LATE_WRITE);
        }
        self
    }

    pub fn is_for(&self, address: &str) -> bool {
        build_address_key(&self.address) == build_address_key(address)
    }

    pub fn is_open(&self) -> bool {
        self.state == EmailState::Ready && self.sent_at.is_none()
    }

    pub fn can_write_again(&self) -> bool {
        self.sent_at.is_none() && self.writes < MOST_WRITES
    }
}

impl EmailWords {
    pub fn build_own(&self) -> Result<Self> {
        let words = Self {
            subject: self.subject.trim().to_string(),
            text: self.text.trim().to_string(),
        };
        let build_error = |text: String| Err(DomainError::InvalidInput(text));
        if words.subject.is_empty() || words.text.is_empty() {
            return build_error("Write a subject and a text.".to_string());
        }
        if words.subject.chars().count() > LONGEST_SUBJECT {
            return build_error(format!(
                "Write a subject of up to {LONGEST_SUBJECT} characters."
            ));
        }
        if words.text.chars().count() > LONGEST_TEXT {
            return build_error(format!("Write a text of up to {LONGEST_TEXT} characters."));
        }
        Ok(words)
    }
}

#[cfg(test)]
#[path = "card_email_tests.rs"]
mod tests;
