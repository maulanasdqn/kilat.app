use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::folder_repo::SurrealFolderRepository;
use super::ROW_FIELDS;
use crate::domain::board_answer::{AnswerDraft, AnswerKind, BoardAnswer};
use crate::domain::folder_port::AnswerRepository;
use crate::domain::port::Result;

const SAVE_ANSWER: &str = "UPSERT type::record('board_answers', $id) SET \
    folder_id = $draft.folder_id, bookmark_id = $draft.bookmark_id, \
    visitor_id = $draft.visitor_id, kind = $draft.kind, name = $draft.name, \
    text = $draft.text, created_at = created_at ?? time::now()";

fn build_like_id(bookmark_id: Uuid, visitor_id: Uuid) -> String {
    format!("{bookmark_id}:{visitor_id}")
}

#[async_trait]
impl AnswerRepository for SurrealFolderRepository {
    async fn save_answer(&self, draft: &AnswerDraft) -> Result<()> {
        let id = match draft.kind {
            AnswerKind::Like => build_like_id(draft.bookmark_id, draft.visitor_id),
            AnswerKind::Comment => Uuid::new_v4().to_string(),
        };
        let vars = json!({ "id": id, "draft": draft });
        self.store.run(SAVE_ANSWER, vars).await
    }

    async fn delete_like(&self, bookmark_id: Uuid, visitor_id: Uuid) -> Result<()> {
        let query = "DELETE type::record('board_answers', $id)";
        let id = build_like_id(bookmark_id, visitor_id);
        self.store.run(query, json!({ "id": id })).await
    }

    async fn list_answers(&self, folder_id: Uuid) -> Result<Vec<BoardAnswer>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM board_answers WHERE folder_id = $folder_id ORDER BY created_at"
        );
        self.store
            .load_rows(&query, json!({ "folder_id": folder_id }))
            .await
    }
}
