use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

const KEY_MINUTES: i64 = 15;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecondStep {
    pub secret: Option<String>,
    pub next_secret: Option<String>,
    pub next_secret_at: Option<DateTime<Utc>>,
    pub started_at: Option<DateTime<Utc>>,
    pub last_turn: i64,
    pub is_lost: bool,
    pub spare_codes: Vec<String>,
}

impl SecondStep {
    pub fn find_fresh_secret(&self, now: DateTime<Utc>) -> Option<&str> {
        let built_at = self.next_secret_at?;
        let is_fresh = now - built_at < Duration::minutes(KEY_MINUTES);
        self.next_secret.as_deref().filter(|_| is_fresh)
    }
}

#[derive(Debug, Clone)]
pub struct StepStart {
    pub secret: String,
    pub turn: i64,
    pub spare_codes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
pub struct OwnerProof {
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
}

#[async_trait]
pub trait SecondStepRepository: Send + Sync {
    async fn find_second_step(&self, person_id: Uuid) -> Result<Option<SecondStep>>;
    async fn save_next_secret(&self, person_id: Uuid, secret: &str) -> Result<()>;
    async fn start_next_secret(&self, person_id: Uuid, start: &StepStart) -> Result<bool>;
    async fn save_spare_codes(&self, person_id: Uuid, codes: &[String]) -> Result<bool>;
    async fn take_step_turn(&self, person_id: Uuid, turn: i64) -> Result<bool>;
    async fn take_spare_code(&self, person_id: Uuid, code: &str) -> Result<bool>;
    async fn hide_lost_step(&self, person_id: Uuid) -> Result<()>;
    async fn delete_second_step(&self, person_id: Uuid) -> Result<()>;
}

#[cfg(test)]
#[path = "second_step_tests.rs"]
mod tests;
