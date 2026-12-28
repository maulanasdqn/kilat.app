use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::account::Person;
use super::port::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MailKind {
    Due,
    Daily,
    Trial,
    Weekly,
    Work,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MailChoices {
    pub stopped: Vec<MailKind>,
    pub key: Option<String>,
    pub daily_at: Option<DateTime<Utc>>,
    pub daily_posts: Vec<String>,
    pub mailed_at: Option<DateTime<Utc>>,
    pub late_posts: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DailyReader {
    #[serde(flatten)]
    pub person: Person,
    pub workspace_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyTurn {
    pub now: DateTime<Utc>,
    pub since: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct WeekTurn {
    pub person_id: Uuid,
    pub workspace_id: Uuid,
    pub monday: NaiveDate,
}

#[async_trait]
pub trait MailChoiceRepository: Send + Sync {
    async fn find_mail_person(&self, person_id: Uuid) -> Result<Option<Person>>;
    async fn list_owners(&self, workspace_id: Uuid) -> Result<Vec<Person>>;
    async fn list_bill_readers(&self, workspace_id: Uuid) -> Result<Vec<Person>> {
        let mut owners = self.list_owners(workspace_id).await?;
        owners.retain(|person| !person.is_unopened);
        Ok(owners)
    }
    async fn find_key_person(&self, key: &str) -> Result<Option<Person>>;
    async fn save_mail_key(&self, person_id: Uuid, key: &str) -> Result<String>;
    async fn save_mail_choice(&self, person_id: Uuid, choice: (MailKind, bool)) -> Result<()>;
    async fn list_daily_readers(&self, since: DateTime<Utc>) -> Result<Vec<DailyReader>>;
    async fn take_daily_turn(&self, person_id: Uuid, turn: DailyTurn) -> Result<bool>;
    async fn save_daily_posts(&self, person_id: Uuid, posts: &[String]) -> Result<()>;
    async fn save_post_mail(&self, person_id: Uuid, mailed_at: DateTime<Utc>) -> Result<()>;
    async fn save_late_posts(&self, person_id: Uuid, posts: &[String]) -> Result<()>;
    async fn list_weekly_readers(&self) -> Result<Vec<DailyReader>>;
    async fn take_week_turn(&self, turn: WeekTurn) -> Result<Option<Vec<String>>>;
    async fn restore_week_turn(&self, turn: WeekTurn) -> Result<()>;
    async fn save_week_keys(&self, turn: WeekTurn, keys: &[String]) -> Result<()>;
}

impl MailKind {
    pub fn get_name(self) -> &'static str {
        match self {
            Self::Due => "due",
            Self::Daily => "daily",
            Self::Trial => "trial",
            Self::Weekly => "weekly",
            Self::Work => "work",
        }
    }
}

impl MailChoices {
    pub fn is_on(&self, kind: MailKind) -> bool {
        !self.stopped.contains(&kind)
    }

    pub fn is_daily_open(&self, since: DateTime<Utc>) -> bool {
        self.is_on(MailKind::Daily) && self.daily_at.is_none_or(|sent| sent < since)
    }
}

impl Person {
    pub fn can_get_mail(&self, kind: MailKind) -> bool {
        self.is_confirmed() && !self.is_unopened && self.mails.is_on(kind)
    }
}
