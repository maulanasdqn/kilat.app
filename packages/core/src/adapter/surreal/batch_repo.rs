use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::SurrealPostRepository;
use crate::domain::port::Result;
use crate::domain::post_batch::{find_batch_limit, BatchRepository, BatchRow, PostBatch};
use crate::domain::week_idea::HIDE_DAYS;

const START_BATCH: &str = "RETURN { \
    LET $id = type::record('post_batches', <string>$batch.workspace_id); \
    LET $old = (SELECT is_open, moved_at FROM ONLY $id); \
    IF $old.is_open = true AND $old.moved_at > <datetime>$limit { RETURN false; }; \
    UPSERT $id CONTENT object::extend($batch, { moved_at: <datetime>$batch.moved_at }) RETURN NONE; \
    RETURN true; }";
const OPEN_BATCH: &str = "RETURN { \
    LET $id = type::record('post_batches', <string>$workspace_id); \
    LET $old = (SELECT is_open, moved_at FROM ONLY $id); \
    IF !$old OR ($old.is_open = true AND $old.moved_at > <datetime>$limit) { RETURN false; }; \
    UPDATE $id SET is_open = true, moved_at = <datetime>$now RETURN NONE; \
    RETURN true; }";
const CLOSE_BATCH: &str = "UPDATE type::record('post_batches', <string>$workspace_id) \
    SET is_open = false RETURN NONE";
const FIND_BATCH: &str =
    "SELECT * OMIT id FROM type::record('post_batches', <string>$workspace_id)";
const SAVE_ROW: &str = "UPDATE type::record('post_batches', <string>$workspace_id) \
    SET rows[$place] = $row, moved_at = time::now() RETURN NONE";
const SAVE_SEEN: &str = "UPDATE type::record('post_batches', <string>$workspace_id) \
    SET seen_at = <datetime>$now RETURN NONE";
const LIST_HIDDEN: &str = "SELECT VALUE key FROM hidden_ideas \
    WHERE workspace_id = $workspace_id AND hidden_at > <datetime>$since";
const HIDE_IDEA: &str =
    "UPSERT type::record('hidden_ideas', string::concat(<string>$workspace_id, ':', $key)) \
    CONTENT { workspace_id: $workspace_id, key: $key, hidden_at: time::now() } RETURN NONE";
const RESTORE_IDEA: &str =
    "DELETE type::record('hidden_ideas', string::concat(<string>$workspace_id, ':', $key))";

#[async_trait]
impl BatchRepository for SurrealPostRepository {
    async fn start_batch(&self, batch: &PostBatch) -> Result<bool> {
        let vars = json!({ "batch": batch, "limit": find_batch_limit(batch.moved_at) });
        let load = || self.store.load_value(START_BATCH, vars.clone());
        Ok(try_conflict_again(load).await? == Value::Bool(true))
    }

    async fn open_batch(&self, workspace_id: Uuid, now: DateTime<Utc>) -> Result<bool> {
        let limit = find_batch_limit(now);
        let vars = json!({ "workspace_id": workspace_id, "now": now, "limit": limit });
        let load = || self.store.load_value(OPEN_BATCH, vars.clone());
        Ok(try_conflict_again(load).await? == Value::Bool(true))
    }

    async fn close_batch(&self, workspace_id: Uuid) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id });
        try_conflict_again(|| self.store.run(CLOSE_BATCH, vars.clone())).await
    }

    async fn find_batch(&self, workspace_id: Uuid) -> Result<Option<PostBatch>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.find_row(FIND_BATCH, vars).await
    }

    async fn save_batch_row(
        &self,
        workspace_id: Uuid,
        (place, row): (usize, &BatchRow),
    ) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "place": place, "row": row });
        try_conflict_again(|| self.store.run(SAVE_ROW, vars.clone())).await
    }

    async fn save_batch_seen(&self, workspace_id: Uuid, now: DateTime<Utc>) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "now": now });
        try_conflict_again(|| self.store.run(SAVE_SEEN, vars.clone())).await
    }

    async fn list_hidden_ideas(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let since = Utc::now() - Duration::days(HIDE_DAYS);
        let vars = json!({ "workspace_id": workspace_id, "since": since });
        self.store.load_rows(LIST_HIDDEN, vars).await
    }

    async fn hide_idea(&self, workspace_id: Uuid, key: &str) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "key": key });
        try_conflict_again(|| self.store.run(HIDE_IDEA, vars.clone())).await
    }

    async fn restore_idea(&self, workspace_id: Uuid, key: &str) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "key": key });
        self.store.run(RESTORE_IDEA, vars).await
    }
}
