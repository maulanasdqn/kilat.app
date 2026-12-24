use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;

use super::hash_id::build_hash_id;
use super::SurrealStore;
use crate::domain::entity::{CacheStats, ScrapeJobResult};
use crate::domain::port::{ResponseCache, Result};

const FIND_CACHE: &str = "SELECT result FROM type::record('scrape_cache', $id) \
    WHERE expires_at > time::now()";
const SAVE_CACHE: &str = "UPSERT type::record('scrape_cache', $id) SET key = $key, \
    result = $result, expires_at = time::now() + duration::from_secs($ttl) RETURN NONE";
const COUNT_CACHE: &str = "count(SELECT id FROM scrape_cache WHERE expires_at > time::now())";
const SIZE_CACHE: &str = "math::sum(SELECT VALUE string::len(<string> result) FROM scrape_cache \
    WHERE expires_at > time::now())";
const FLUSH_CACHE: &str = "array::len(DELETE scrape_cache RETURN BEFORE)";
const DELETE_EXPIRED: &str =
    "array::len(DELETE scrape_cache WHERE expires_at <= time::now() RETURN BEFORE)";

#[derive(Deserialize)]
struct CachedRow {
    result: ScrapeJobResult,
}

pub struct SurrealResponseCache {
    store: SurrealStore,
    default_ttl_secs: u64,
}

impl SurrealResponseCache {
    pub fn new(store: SurrealStore, default_ttl_secs: u64) -> Self {
        Self {
            store,
            default_ttl_secs,
        }
    }
}

fn to_count(count: i64) -> u64 {
    u64::try_from(count).unwrap_or_default()
}

#[async_trait]
impl ResponseCache for SurrealResponseCache {
    async fn get(&self, url: &str) -> Result<Option<ScrapeJobResult>> {
        let vars = json!({ "id": build_hash_id(url) });
        let row: Option<CachedRow> = self.store.find_row(FIND_CACHE, vars).await?;
        Ok(row.map(|row| row.result))
    }

    async fn set(&self, url: &str, result: &ScrapeJobResult, ttl_secs: Option<u64>) -> Result<()> {
        let ttl = ttl_secs.unwrap_or(self.default_ttl_secs);
        let vars = json!({ "id": build_hash_id(url), "key": url, "result": result, "ttl": ttl });
        self.store.run(SAVE_CACHE, vars).await
    }

    async fn flush(&self) -> Result<u64> {
        Ok(to_count(
            self.store
                .load_count(&format!("RETURN {FLUSH_CACHE}"), json!({}))
                .await?,
        ))
    }

    async fn stats(&self) -> Result<CacheStats> {
        let keys = self
            .store
            .load_count(&format!("RETURN {COUNT_CACHE}"), json!({}))
            .await?;
        let size_bytes = self
            .store
            .load_count(&format!("RETURN {SIZE_CACHE}"), json!({}))
            .await?;
        Ok(CacheStats {
            keys: to_count(keys),
            size_bytes: to_count(size_bytes),
        })
    }

    async fn delete_expired(&self) -> Result<u64> {
        let query = format!("RETURN {DELETE_EXPIRED}");
        Ok(to_count(self.store.load_count(&query, json!({})).await?))
    }
}
