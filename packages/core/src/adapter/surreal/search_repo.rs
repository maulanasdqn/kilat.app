use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::port::Result;
use crate::domain::search_port::SearchRepository;
use crate::domain::search_wait::SearchWait;
use crate::domain::source_search::{SearchOutcome, SearchTopic, SearchVisit, SourceSearch};

const SEARCH_ROW: &str = "fn::find_search_row($catalog_id, $topic)";
const START_SEARCH: &str = "RETURN {
    LET $row = fn::find_search_row($catalog_id, $topic);
    LET $old = (SELECT VALUE started_at FROM ONLY $row);
    LET $known = IF $seen THEN <datetime>$seen END;
    IF $old IS NOT $known { RETURN 0; };
    UPSERT $row SET catalog_id = $catalog_id, source = $topic.source, word = $topic.word,
        country = $topic.country, is_name = $topic.is_name,
        tried_at = tried_at ?? time::now(), state = 'running', priority = $priority, row_count = 0,
        job_id = NONE, next_try_at = NONE, finished_at = NONE, started_at = time::now();
    RETURN 1;
}";
const SAVE_OUTCOME: &str = "UPDATE source_searches SET state = $outcome.state, \
    row_count = $outcome.row_count, shop_id = $outcome.shop_id, finished_at = time::now(), \
    next_try_at = IF $outcome.next_try_at THEN <datetime>$outcome.next_try_at END, \
    looked_at = IF $is_look THEN time::now() ELSE looked_at END, \
    tried_at = IF $is_look THEN NONE ELSE tried_at END \
    WHERE job_id = $job_id RETURN NONE";
const LIST_FAILED: &str = "SELECT * FROM source_searches WHERE catalog_id = $catalog_id \
    AND state = 'failed' AND priority > $daily ORDER BY started_at LIMIT 200";
const LIST_SEARCHES: &str = "SELECT * FROM \
    $topics.map(|$topic: any| fn::find_search_row($catalog_id, $topic))";
const LIST_STARTED: &str =
    "SELECT source, word, country, is_name ?? false AS is_name, started_at FROM source_searches \
    WHERE catalog_id = $catalog_id AND started_at > <datetime>$since";
const SAVE_VISIT: &str = "UPSERT type::record('search_visits', \
    [$workspace_id, $visit.word, $visit.country]) SET workspace_id = $workspace_id, \
    word = $visit.word, country = $visit.country, visited_at = time::now() RETURN NONE";
const LIST_VISITS: &str = "SELECT word, country, visited_at FROM search_visits \
    WHERE workspace_id = $workspace_id ORDER BY visited_at DESC LIMIT $limit";
const SAVE_WAIT: &str = "UPSERT type::record('search_waits', \
    [$wait.workspace_id, $wait.word, $wait.country]) SET catalog_id = $wait.catalog_id, \
    workspace_id = $wait.workspace_id, person_id = person_id ?? $wait.person_id, \
    word = $wait.word, country = $wait.country, \
    asked_at = asked_at ?? <datetime>$wait.asked_at RETURN NONE";
const LIST_WAITS: &str = "SELECT catalog_id, workspace_id, person_id, word, country, asked_at \
    FROM search_waits ORDER BY asked_at LIMIT 200";
const TAKE_WAIT: &str = "RETURN array::len((DELETE type::record('search_waits', \
    [$workspace_id, $visit.word, $visit.country]) RETURN BEFORE))";
const COUNT_SLOTS: &str =
    "RETURN (SELECT VALUE count FROM ONLY type::record('use_counts', $key)) ?? 0";
const TAKE_SLOT: &str = "RETURN {
    LET $row = type::record('use_counts', $key);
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

fn build_vars(catalog_id: Uuid, topic: &SearchTopic) -> Value {
    json!({ "catalog_id": catalog_id, "topic": topic })
}

#[async_trait]
impl SearchRepository for SurrealSearchRepository {
    async fn find_search(
        &self,
        catalog_id: Uuid,
        topic: &SearchTopic,
    ) -> Result<Option<SourceSearch>> {
        let query = format!("SELECT * FROM {SEARCH_ROW}");
        let vars = build_vars(catalog_id, topic);
        self.store.find_row(&query, vars).await
    }

    async fn try_start_search(
        &self,
        catalog_id: Uuid,
        (topic, priority): (&SearchTopic, i16),
    ) -> Result<bool> {
        let found = self.find_search(catalog_id, topic).await?;
        let is_joined = found
            .as_ref()
            .is_some_and(|old| !old.is_open(Utc::now(), priority));
        if is_joined {
            return Ok(false);
        }
        let mut vars = build_vars(catalog_id, topic);
        vars["priority"] = json!(priority);
        vars["seen"] = json!(found.map(|old| old.started_at));
        Ok(self.store.load_count(START_SEARCH, vars).await? == 1)
    }

    async fn save_search_job(
        &self,
        catalog_id: Uuid,
        (topic, job_id): (&SearchTopic, Uuid),
    ) -> Result<()> {
        let mut vars = build_vars(catalog_id, topic);
        vars["job_id"] = json!(job_id);
        let query = format!("UPDATE {SEARCH_ROW} SET job_id = $job_id RETURN NONE");
        self.store.run(&query, vars).await
    }

    async fn list_searches(
        &self,
        catalog_id: Uuid,
        topics: &[SearchTopic],
    ) -> Result<Vec<SourceSearch>> {
        if topics.is_empty() {
            return Ok(Vec::new());
        }
        let vars = json!({ "catalog_id": catalog_id, "topics": topics });
        self.store.load_rows(LIST_SEARCHES, vars).await
    }

    async fn list_started(
        &self,
        catalog_id: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<SearchTopic>> {
        let vars = json!({ "catalog_id": catalog_id, "since": since });
        self.store.load_rows(LIST_STARTED, vars).await
    }

    async fn delete_search(&self, catalog_id: Uuid, topic: &SearchTopic) -> Result<()> {
        let query = format!("DELETE {SEARCH_ROW}");
        self.store.run(&query, build_vars(catalog_id, topic)).await
    }

    async fn find_job_search(&self, job_id: Uuid) -> Result<Option<SourceSearch>> {
        let query = "SELECT * FROM source_searches WHERE job_id = $job_id LIMIT 1";
        let vars = json!({ "job_id": job_id });
        self.store.find_row(query, vars).await
    }

    async fn save_outcome(&self, job_id: Uuid, outcome: &SearchOutcome) -> Result<()> {
        let vars = json!({ "job_id": job_id, "outcome": outcome, "is_look": outcome.is_look() });
        self.store.run(SAVE_OUTCOME, vars).await
    }

    async fn list_failed(&self, catalog_id: Uuid) -> Result<Vec<SourceSearch>> {
        let daily = crate::domain::source_search::DAILY_PRIORITY;
        let vars = json!({ "catalog_id": catalog_id, "daily": daily });
        self.store.load_rows(LIST_FAILED, vars).await
    }

    async fn save_visit(&self, workspace_id: Uuid, visit: &SearchVisit) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "visit": visit });
        self.store.run(SAVE_VISIT, vars).await
    }

    async fn list_visits(&self, workspace_id: Uuid, limit: i64) -> Result<Vec<SearchVisit>> {
        let vars = json!({ "workspace_id": workspace_id, "limit": limit });
        self.store.load_rows(LIST_VISITS, vars).await
    }

    async fn save_wait(&self, wait: &SearchWait) -> Result<()> {
        self.store.run(SAVE_WAIT, json!({ "wait": wait })).await
    }

    async fn list_waits(&self) -> Result<Vec<SearchWait>> {
        self.store.load_rows(LIST_WAITS, json!({})).await
    }

    async fn try_take_wait(&self, workspace_id: Uuid, visit: &SearchVisit) -> Result<bool> {
        let vars = json!({ "workspace_id": workspace_id, "visit": visit });
        Ok(self.store.load_count(TAKE_WAIT, vars).await? > 0)
    }

    async fn try_take_slot(&self, key: &str, limit: i64) -> Result<bool> {
        let vars = json!({ "key": key, "limit": limit });
        Ok(self.store.load_count(TAKE_SLOT, vars).await? == 1)
    }

    async fn count_slots(&self, key: &str) -> Result<i64> {
        self.store
            .load_count(COUNT_SLOTS, json!({ "key": key }))
            .await
    }
}
