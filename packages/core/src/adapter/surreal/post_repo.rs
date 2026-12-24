use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::folder_repo::build_missing_error;
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::port::Result;
use crate::domain::post::{find_write_limit, Post, PostDraft};
use crate::domain::post_port::PostRepository;

const CREATE_POST: &str = "CREATE type::record('posts', rand::uuid::v4()) SET \
    workspace_id = $workspace_id, ad_id = $draft.ad_id, idea = $draft.idea, \
    product = $draft.product, language = $draft.language, state = 'writing', words = {}, \
    claims = [], proofs = [], change_count = 0, started_at = time::now(), \
    created_at = time::now()";
const SAVE_POST: &str = "UPDATE type::record('posts', <uuid>$post.id) SET \
    product = $post.product, state = $post.state, problem = $post.problem, words = $post.words, \
    claims = $post.claims, before = $post.before, proofs = $post.proofs, change_count = $post.change_count, \
    started_at = <datetime>$post.started_at, \
    used_at = IF $post.used_at THEN <datetime>$post.used_at END WHERE !is_deleted RETURN NONE";
const COUNT_POSTS: &str = "RETURN count(SELECT id FROM posts WHERE workspace_id = $workspace_id \
    AND created_at >= <datetime>$since AND (is_deleted OR words.text OR \
        (state = 'writing' AND started_at > <datetime>$late)))";

const DELETE_POST: &str = "{ \
    LET $row = (SELECT * FROM ONLY type::record('posts', <uuid>$id)); \
    IF $row.workspace_id != $workspace_id { RETURN NONE; }; \
    IF $row.words.text { \
        UPDATE $row.id CONTENT { workspace_id: $workspace_id, created_at: $row.created_at, \
            is_deleted: true } RETURN NONE; \
    } ELSE { DELETE $row.id; }; \
    }";

pub struct SurrealPostRepository {
    store: SurrealStore,
}

impl SurrealPostRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl PostRepository for SurrealPostRepository {
    async fn create_post(&self, workspace_id: Uuid, draft: &PostDraft) -> Result<Post> {
        let query = format!("{CREATE_POST} RETURN {ROW_FIELDS}");
        let vars = json!({ "workspace_id": workspace_id, "draft": draft });
        let created = self.store.find_row(&query, vars).await?;
        created.ok_or_else(|| build_missing_error("post"))
    }

    async fn find_post(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<Post>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record('posts', <uuid>$id) \
                WHERE workspace_id = $workspace_id AND !is_deleted"
        );
        let vars = json!({ "id": id, "workspace_id": workspace_id });
        self.store.find_row(&query, vars).await
    }

    async fn list_posts(&self, workspace_id: Uuid) -> Result<Vec<Post>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM posts WHERE workspace_id = $workspace_id AND !is_deleted \
                ORDER BY created_at DESC LIMIT 200"
        );
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(&query, vars).await
    }

    async fn count_posts(&self, workspace_id: Uuid, since: DateTime<Utc>) -> Result<i64> {
        let late = find_write_limit(Utc::now());
        let vars = json!({ "workspace_id": workspace_id, "since": since, "late": late });
        self.store.load_count(COUNT_POSTS, vars).await
    }

    async fn save_post(&self, post: &Post) -> Result<()> {
        self.store.run(SAVE_POST, json!({ "post": post })).await
    }

    async fn delete_post(&self, workspace_id: Uuid, id: Uuid) -> Result<()> {
        let vars = json!({ "id": id, "workspace_id": workspace_id });
        self.store.run(DELETE_POST, vars).await
    }
}
