use async_trait::async_trait;
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::brand_search::{BrandSearch, SearchRepository, SearchState, SearchTopic};
use crate::domain::port::Result;

const FIND_SEARCH: &str = "SELECT state, started_at \
    FROM type::record('brand_searches', [$catalog_id, $topic.product_type, $topic.country])";
const START_SEARCH: &str = "RETURN {
    LET $row = type::record('brand_searches', [$catalog_id, $topic.product_type, $topic.country]);
    LET $old = (SELECT state, started_at FROM ONLY $row);
    IF $old IS NOT NONE AND $old.started_at > <datetime>$open_times[$old.state] { RETURN 0; };
    UPSERT $row SET catalog_id = $catalog_id, product_type = $topic.product_type,
        country = $topic.country, state = 'running', started_at = time::now();
    RETURN 1;
}";
const FINISH_SEARCH: &str = "UPDATE type::record('brand_searches', \
    [$catalog_id, $topic.product_type, $topic.country]) SET state = $state, finished_at = time::now()";
const TAKE_READ: &str = "RETURN {
    LET $row = type::record('voice_reads', $month);
    IF ((SELECT VALUE count FROM ONLY $row) ?? 0) >= $limit { RETURN 0; };
    UPSERT $row SET count = (count ?? 0) + 1;
    RETURN 1;
}";

pub struct SurrealSearchRepository {
    store: SurrealStore,
}

impl SurrealSearchRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

fn build_open_times() -> Value {
    let now = Utc::now();
    json!({
        "running": SearchState::Running.find_open_time(now),
        "found": SearchState::Found.find_open_time(now),
        "failed": SearchState::Failed.find_open_time(now),
    })
}

#[async_trait]
impl SearchRepository for SurrealSearchRepository {
    async fn find_search(
        &self,
        catalog_id: Uuid,
        topic: &SearchTopic,
    ) -> Result<Option<BrandSearch>> {
        let vars = json!({ "catalog_id": catalog_id, "topic": topic });
        self.store.find_row(FIND_SEARCH, vars).await
    }

    async fn try_start_search(&self, catalog_id: Uuid, topic: &SearchTopic) -> Result<bool> {
        let open_times = build_open_times();
        let vars = json!({ "catalog_id": catalog_id, "topic": topic, "open_times": open_times });
        Ok(self.store.load_count(START_SEARCH, vars).await? == 1)
    }

    async fn save_search(
        &self,
        catalog_id: Uuid,
        (topic, state): (&SearchTopic, SearchState),
    ) -> Result<()> {
        let vars = json!({ "catalog_id": catalog_id, "topic": topic, "state": state });
        self.store.run(FINISH_SEARCH, vars).await
    }

    async fn try_take_read(&self, month: &str, limit: i64) -> Result<bool> {
        let vars = json!({ "month": month, "limit": limit });
        Ok(self.store.load_count(TAKE_READ, vars).await? == 1)
    }
}
