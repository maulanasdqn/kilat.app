use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::lock;
use crate::domain::brand_search::{BrandSearch, SearchRepository, SearchState, SearchTopic};
use crate::domain::port::Result;

type SearchKey = (Uuid, String, String);

#[derive(Default)]
pub struct MemorySearchRepository {
    searches: Mutex<HashMap<SearchKey, BrandSearch>>,
    reads: Mutex<HashMap<String, i64>>,
}

fn build_key(catalog_id: Uuid, topic: &SearchTopic) -> SearchKey {
    let topic = topic.clone();
    (catalog_id, topic.product_type, topic.country)
}

#[async_trait]
impl SearchRepository for MemorySearchRepository {
    async fn find_search(
        &self,
        catalog_id: Uuid,
        topic: &SearchTopic,
    ) -> Result<Option<BrandSearch>> {
        let searches = lock(&self.searches);
        Ok(searches.get(&build_key(catalog_id, topic)).cloned())
    }

    async fn try_start_search(&self, catalog_id: Uuid, topic: &SearchTopic) -> Result<bool> {
        let mut searches = lock(&self.searches);
        let key = build_key(catalog_id, topic);
        let started_at = Utc::now();
        if searches
            .get(&key)
            .is_some_and(|old| !old.is_open(started_at))
        {
            return Ok(false);
        }
        let state = SearchState::Running;
        searches.insert(key, BrandSearch { state, started_at });
        Ok(true)
    }

    async fn save_search(
        &self,
        catalog_id: Uuid,
        (topic, state): (&SearchTopic, SearchState),
    ) -> Result<()> {
        let mut searches = lock(&self.searches);
        if let Some(search) = searches.get_mut(&build_key(catalog_id, topic)) {
            search.state = state;
        }
        Ok(())
    }

    async fn try_take_read(&self, month: &str, limit: i64) -> Result<bool> {
        let mut reads = lock(&self.reads);
        let count = reads.entry(month.to_string()).or_default();
        if *count >= limit {
            return Ok(false);
        }
        *count += 1;
        Ok(true)
    }
}
