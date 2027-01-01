use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::port::Result;
use super::search_wait::SearchWait;
use super::source_search::{SearchOutcome, SearchTopic, SearchVisit, SourceSearch};

#[async_trait]
pub trait SearchRepository: Send + Sync {
    async fn find_search(
        &self,
        catalog_id: Uuid,
        topic: &SearchTopic,
    ) -> Result<Option<SourceSearch>>;
    async fn try_start_search(
        &self,
        catalog_id: Uuid,
        (topic, priority): (&SearchTopic, i16),
    ) -> Result<bool>;
    async fn save_search_job(
        &self,
        catalog_id: Uuid,
        (topic, job_id): (&SearchTopic, Uuid),
    ) -> Result<()>;
    async fn list_searches(
        &self,
        catalog_id: Uuid,
        topics: &[SearchTopic],
    ) -> Result<Vec<SourceSearch>>;
    async fn list_started(
        &self,
        catalog_id: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<SearchTopic>>;
    async fn delete_search(&self, catalog_id: Uuid, topic: &SearchTopic) -> Result<()>;
    async fn find_job_search(&self, job_id: Uuid) -> Result<Option<SourceSearch>>;
    async fn save_outcome(&self, job_id: Uuid, outcome: &SearchOutcome) -> Result<()>;
    async fn list_failed(&self, catalog_id: Uuid) -> Result<Vec<SourceSearch>>;
    async fn save_visit(&self, workspace_id: Uuid, visit: &SearchVisit) -> Result<()>;
    async fn list_visits(&self, workspace_id: Uuid, limit: i64) -> Result<Vec<SearchVisit>>;
    async fn save_wait(&self, wait: &SearchWait) -> Result<()>;
    async fn list_waits(&self) -> Result<Vec<SearchWait>>;
    async fn try_take_wait(&self, workspace_id: Uuid, visit: &SearchVisit) -> Result<bool>;
    async fn try_take_slot(&self, key: &str, limit: i64) -> Result<bool>;
    async fn count_slots(&self, key: &str) -> Result<i64>;
}
