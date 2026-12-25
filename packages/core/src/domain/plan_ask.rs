use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::port::Result;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanAsk {
    pub workspace_id: Uuid,
    pub person_id: Uuid,
    pub asked_at: DateTime<Utc>,
    pub idea: Option<String>,
    pub request: Value,
    #[serde(default)]
    pub is_open: bool,
}

impl PlanAsk {
    #[must_use]
    pub fn join_old(self, old: Option<Self>) -> Self {
        let old = old.filter(|old| old.is_open && old.idea.is_some());
        match old {
            Some(old) if self.idea.is_none() => Self {
                idea: old.idea,
                request: old.request,
                ..self
            },
            _ => self,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskMail {
    pub person_id: Uuid,
    pub day: NaiveDate,
    pub sent_at: DateTime<Utc>,
}

#[async_trait]
pub trait PlanAskRepository: Send + Sync {
    async fn save_ask(&self, ask: &PlanAsk) -> Result<()>;
    async fn find_ask(&self, workspace_id: Uuid, person_id: Uuid) -> Result<Option<PlanAsk>>;
    async fn find_last_idea(&self, workspace_id: Uuid) -> Result<Option<PlanAsk>>;
    async fn list_open_asks(&self, since: DateTime<Utc>) -> Result<Vec<PlanAsk>>;
    async fn try_close_ask(&self, ask: &PlanAsk) -> Result<bool>;
    async fn try_take_mail(&self, workspace_id: Uuid, mail: &AskMail) -> Result<bool>;
    async fn find_mail(&self, workspace_id: Uuid) -> Result<Option<AskMail>>;
    async fn delete_mail(&self, workspace_id: Uuid) -> Result<()>;
}
