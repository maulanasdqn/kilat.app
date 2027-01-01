use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::port::Result;
use crate::domain::search_port::SearchRepository;
use crate::domain::search_wait::SearchWait;
use crate::domain::source_search::{
    SearchOutcome, SearchState, SearchTopic, SearchVisit, SourceSearch,
};

struct SearchRow {
    catalog_id: Uuid,
    job_id: Option<Uuid>,
    search: SourceSearch,
}

#[derive(Default)]
pub struct MemorySearchRepository {
    rows: Mutex<Vec<SearchRow>>,
    visits: Mutex<Vec<(Uuid, SearchVisit)>>,
    waits: Mutex<Vec<SearchWait>>,
    counts: Mutex<HashMap<String, i64>>,
}

impl SearchRow {
    fn is_match(&self, catalog_id: Uuid, topic: &SearchTopic) -> bool {
        self.catalog_id == catalog_id && self.search.topic == *topic
    }
}

impl MemorySearchRepository {
    pub fn move_back(&self, time: Duration) {
        for row in lock(&self.rows).iter_mut() {
            let search = &mut row.search;
            search.started_at -= time;
            search.looked_at = search.looked_at.map(|at| at - time);
            search.tried_at = search.tried_at.map(|at| at - time);
        }
    }
}

#[async_trait]
impl SearchRepository for MemorySearchRepository {
    async fn find_search(
        &self,
        catalog_id: Uuid,
        topic: &SearchTopic,
    ) -> Result<Option<SourceSearch>> {
        let rows = lock(&self.rows);
        let found = rows.iter().find(|row| row.is_match(catalog_id, topic));
        Ok(found.map(|row| row.search.clone()))
    }

    async fn try_start_search(
        &self,
        catalog_id: Uuid,
        (topic, priority): (&SearchTopic, i16),
    ) -> Result<bool> {
        let mut rows = lock(&self.rows);
        let started_at = Utc::now();
        let is_joined = rows.iter().any(|row| {
            row.is_match(catalog_id, topic) && !row.search.is_open(started_at, priority)
        });
        if is_joined {
            return Ok(false);
        }
        let old = rows.iter().find(|row| row.is_match(catalog_id, topic));
        let looked_at = old.and_then(|row| row.search.looked_at);
        let tried_at = old.and_then(|row| row.search.tried_at);
        rows.retain(|row| !row.is_match(catalog_id, topic));
        rows.push(SearchRow {
            catalog_id,
            job_id: None,
            search: SourceSearch {
                topic: topic.clone(),
                state: SearchState::Running,
                priority,
                row_count: 0,
                started_at,
                shop_id: None,
                next_try_at: None,
                looked_at,
                tried_at: tried_at.or(Some(started_at)),
            },
        });
        Ok(true)
    }

    async fn save_search_job(
        &self,
        catalog_id: Uuid,
        (topic, job_id): (&SearchTopic, Uuid),
    ) -> Result<()> {
        let mut rows = lock(&self.rows);
        let found = rows.iter_mut().find(|row| row.is_match(catalog_id, topic));
        if let Some(row) = found {
            row.job_id = Some(job_id);
        }
        Ok(())
    }

    async fn list_searches(
        &self,
        catalog_id: Uuid,
        topics: &[SearchTopic],
    ) -> Result<Vec<SourceSearch>> {
        let rows = lock(&self.rows);
        let owned = rows.iter().filter(|row| row.catalog_id == catalog_id);
        let found = owned.filter(|row| topics.contains(&row.search.topic));
        Ok(found.map(|row| row.search.clone()).collect())
    }

    async fn list_started(
        &self,
        catalog_id: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<SearchTopic>> {
        let rows = lock(&self.rows);
        let owned = rows.iter().filter(|row| row.catalog_id == catalog_id);
        let found = owned.filter(|row| row.search.started_at > since);
        Ok(found.map(|row| row.search.topic.clone()).collect())
    }

    async fn delete_search(&self, catalog_id: Uuid, topic: &SearchTopic) -> Result<()> {
        lock(&self.rows).retain(|row| !row.is_match(catalog_id, topic));
        Ok(())
    }

    async fn find_job_search(&self, job_id: Uuid) -> Result<Option<SourceSearch>> {
        let rows = lock(&self.rows);
        let found = rows.iter().find(|row| row.job_id == Some(job_id));
        Ok(found.map(|row| row.search.clone()))
    }

    async fn save_outcome(&self, job_id: Uuid, outcome: &SearchOutcome) -> Result<()> {
        let mut rows = lock(&self.rows);
        if let Some(row) = rows.iter_mut().find(|row| row.job_id == Some(job_id)) {
            row.search.state = outcome.state;
            row.search.row_count = outcome.row_count;
            row.search.shop_id = outcome.shop_id;
            row.search.next_try_at = outcome.next_try_at;
            if outcome.is_look() {
                row.search.looked_at = Some(Utc::now());
                row.search.tried_at = None;
            }
        }
        Ok(())
    }

    async fn list_failed(&self, catalog_id: Uuid) -> Result<Vec<SourceSearch>> {
        let rows = lock(&self.rows);
        let owned = rows.iter().filter(|row| row.catalog_id == catalog_id);
        let failed = owned.filter(|row| row.search.has_next_day());
        Ok(failed.map(|row| row.search.clone()).collect())
    }

    async fn save_visit(&self, workspace_id: Uuid, visit: &SearchVisit) -> Result<()> {
        let mut visits = lock(&self.visits);
        visits.retain(|(id, old)| *id != workspace_id || old != visit);
        visits.insert(0, (workspace_id, visit.clone()));
        Ok(())
    }

    async fn list_visits(&self, workspace_id: Uuid, limit: i64) -> Result<Vec<SearchVisit>> {
        let visits = lock(&self.visits);
        let owned = visits.iter().filter(|(id, _)| *id == workspace_id);
        let limit = usize::try_from(limit).unwrap_or_default();
        Ok(owned.take(limit).map(|(_, visit)| visit.clone()).collect())
    }

    async fn save_wait(&self, wait: &SearchWait) -> Result<()> {
        let mut waits = lock(&self.waits);
        let (owner, visit) = (wait.workspace_id, wait.build_visit());
        if !waits
            .iter()
            .any(|old| old.workspace_id == owner && old.build_visit() == visit)
        {
            waits.push(wait.clone());
        }
        Ok(())
    }

    async fn list_waits(&self) -> Result<Vec<SearchWait>> {
        Ok(lock(&self.waits).clone())
    }

    async fn try_take_wait(&self, workspace_id: Uuid, visit: &SearchVisit) -> Result<bool> {
        let mut waits = lock(&self.waits);
        let count = waits.len();
        waits.retain(|wait| wait.workspace_id != workspace_id || wait.build_visit() != *visit);
        Ok(waits.len() < count)
    }

    async fn try_take_slot(&self, key: &str, limit: i64) -> Result<bool> {
        let mut counts = lock(&self.counts);
        let count = counts.entry(key.to_string()).or_default();
        if *count >= limit {
            return Ok(false);
        }
        *count += 1;
        Ok(true)
    }

    async fn count_slots(&self, key: &str) -> Result<i64> {
        Ok(lock(&self.counts).get(key).copied().unwrap_or_default())
    }
}
