use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::retry::run_with_retries;
use super::SurrealPostRepository;
use crate::domain::port::Result;
use crate::domain::post::Post;
use crate::domain::post_result::{ResultRepository, SavedNumbers};
use crate::domain::result_question::QuestionStop;

const LIST_POSTED: &str = "SELECT record::id(id) AS id, words, product, moved, language, state, \
    started_at, created_at, posted, article, carousel FROM posts WHERE workspace_id = $workspace_id \
    AND !is_deleted AND array::len(posted ?? []) > 0 ORDER BY created_at DESC LIMIT 2000";
const LIST_NUMBERS: &str = "SELECT post_id, turn, numbers, saved_at FROM post_numbers \
    WHERE workspace_id = $workspace_id";
const SAVE_NUMBERS: &str =
    "UPSERT type::record('post_numbers', string::concat($saved.post_id, ':', $saved.turn)) \
    CONTENT object::extend($saved, { workspace_id: $workspace_id }) RETURN NONE";
const LIST_STOPS: &str = "SELECT post_id, turn, stopped_at FROM result_stops \
    WHERE workspace_id = $workspace_id";
const SAVE_STOP: &str =
    "UPSERT type::record('result_stops', string::concat($stop.post_id, ':', $stop.turn)) \
    CONTENT object::extend($stop, { workspace_id: $workspace_id }) RETURN NONE";

#[async_trait]
impl ResultRepository for SurrealPostRepository {
    async fn list_posted(&self, workspace_id: Uuid) -> Result<Vec<Post>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_POSTED, vars).await
    }

    async fn list_numbers(&self, workspace_id: Uuid) -> Result<Vec<SavedNumbers>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_NUMBERS, vars).await
    }

    async fn save_numbers(&self, workspace_id: Uuid, saved: &SavedNumbers) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "saved": saved });
        run_with_retries(|| self.store.run(SAVE_NUMBERS, vars.clone())).await
    }

    async fn list_stops(&self, workspace_id: Uuid) -> Result<Vec<QuestionStop>> {
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(LIST_STOPS, vars).await
    }

    async fn save_stop(&self, workspace_id: Uuid, stop: &QuestionStop) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "stop": stop });
        run_with_retries(|| self.store.run(SAVE_STOP, vars.clone())).await
    }
}
