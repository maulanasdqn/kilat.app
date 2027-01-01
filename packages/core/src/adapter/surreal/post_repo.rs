use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use super::folder_repo::build_missing_error;
use super::post_list::{build_count_query, build_group_query, build_vars};
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::port::Result;
use crate::domain::post::{find_write_limit, Post};
use crate::domain::post_list::{PostCounts, PostGroup, PostSearch};
use crate::domain::post_plan::{OwnedPost, PlanTurn};
use crate::domain::post_port::{PostDraft, PostRepository};

const CREATE_POST: &str = "CREATE type::record('posts', rand::uuid::v4()) SET \
    workspace_id = $workspace_id, ad_id = $draft.ad_id, idea = $draft.idea, theme = $draft.theme, question_id = $draft.question_id, like_id = $draft.like_id, \
    opening = $draft.opening, angle = $draft.angle, copy_of = $draft.copy_of, article = $draft.article, \
    product = $draft.product, language = $draft.language, state = 'writing', words = {}, \
    claims = [], proofs = [], video = {}, change_count = 0, started_at = time::now(), \
    created_at = time::now()";
pub(super) const SAVE_POST: &str = "UPDATE type::record('posts', <uuid>$post.id) SET \
    product = $post.product, state = $post.state, problem = $post.problem, words = $post.words, \
    place_words = $post.place_words, claims = $post.claims, before = $post.before, kept_words = $post.kept_words, proofs = $post.proofs, change_count = $post.change_count, \
    plan = $post.plan, posted = $post.posted, video = $post.video, carousel = $post.carousel, article = $post.article, stock_stop = $post.stock_stop, \
    due_at = IF $post.plan THEN <datetime>$post.plan.goes_out_at END, \
    started_at = <datetime>$post.started_at, is_held = $is_held, \
    yes_step_at = IF yes_step = $yes_step THEN yes_step_at ELSE time::now() END, \
    yes_mail_at = IF yes_step = $yes_step THEN yes_mail_at END, yes_step = $yes_step, \
    used_at = IF $post.used_at THEN <datetime>$post.used_at END WHERE !is_deleted";
const COUNT_POSTS: &str = "RETURN count(SELECT id FROM posts WHERE workspace_id = $workspace_id \
    AND !moved AND !copy_of AND created_at >= <datetime>$since AND (is_deleted OR words.text OR \
        (state = 'writing' AND started_at > <datetime>$late)))";

#[path = "stock_repo.rs"]
mod stock_repo;

const LIST_PLANNED: &str = "FROM posts WHERE workspace_id = $workspace_id AND !is_deleted \
    AND (due_at OR array::len(posted ?? []) > 0) ORDER BY created_at DESC LIMIT 500";
const TAKE_DUE: &str = "UPDATE (SELECT VALUE id FROM posts \
    WHERE due_at > <datetime>$since AND due_at <= <datetime>$until \
    AND !is_deleted AND !fn::is_closed(workspace_id)) \
    SET {field} = due_at WHERE {field} != due_at{also}";
const SAVE_PHONED: &str = "UPDATE type::record('posts', <uuid>$id) SET phoned_for = due_at \
    WHERE due_at = <datetime>$due_at RETURN NONE";

const DELETE_POST: &str = "{ \
    LET $row = (SELECT * FROM ONLY type::record('posts', <uuid>$id)); \
    IF $row.workspace_id != $workspace_id { RETURN NONE; }; \
    DELETE type::record('post_videos', <uuid>$id); \
    DELETE post_numbers WHERE workspace_id = $workspace_id AND post_id = $id; \
    DELETE result_stops WHERE workspace_id = $workspace_id AND post_id = $id; \
    IF $row.words.text AND !$row.moved { \
        UPDATE $row.id CONTENT { workspace_id: $workspace_id, created_at: $row.created_at, \
            is_deleted: true } RETURN NONE; \
    } ELSE { DELETE $row.id; }; \
    }";

fn build_due_query(turn: PlanTurn) -> String {
    let (field, also) = match turn {
        PlanTurn::Remind => ("reminded_for", " AND !is_held"),
        PlanTurn::Mail => ("mailed_for", " AND !is_held AND phoned_for = due_at"),
        PlanTurn::AskAgain => (
            "asked_again_for",
            " AND yes_step = 'waits' AND yes_mail_at AND yes_mail_at < time::now() - 1h",
        ),
        PlanTurn::ReadPrice => ("price_read_for", ""),
        PlanTurn::ReadStock => ("stock_read_for", ""),
    };
    let query = TAKE_DUE.replace("{field}", field).replace("{also}", also);
    format!("{query} RETURN {ROW_FIELDS}")
}

pub struct SurrealPostRepository {
    pub(super) store: SurrealStore,
}

impl SurrealPostRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

pub(super) fn build_post_vars(post: &Post) -> Value {
    json!({
        "post": post,
        "is_held": post.is_held(),
        "yes_step": post.find_yes_step(),
    })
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

    async fn find_copy(
        &self,
        workspace_id: Uuid,
        (id, is_article): (Uuid, bool),
    ) -> Result<Option<Post>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM posts WHERE workspace_id = $workspace_id \
                AND copy_of = $id AND !!article = $is_article AND !is_deleted ORDER BY created_at, id LIMIT 1"
        );
        let vars = json!({ "id": id, "workspace_id": workspace_id, "is_article": is_article });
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

    async fn list_ad_posts(&self, workspace_id: Uuid, ad_ids: &[Uuid]) -> Result<Vec<Post>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM posts WHERE workspace_id = $workspace_id AND !is_deleted \
                AND ad_id IN $ad_ids ORDER BY created_at DESC LIMIT 200"
        );
        let vars = json!({ "workspace_id": workspace_id, "ad_ids": ad_ids });
        self.store.load_rows(&query, vars).await
    }

    async fn list_group(
        &self,
        workspace_id: Uuid,
        (group, search): (PostGroup, &PostSearch),
        max: usize,
    ) -> Result<Vec<Post>> {
        let query = build_group_query(group, search, max);
        let vars = build_vars(workspace_id, search);
        self.store.load_rows(&query, vars).await
    }

    async fn count_groups(&self, workspace_id: Uuid, search: &PostSearch) -> Result<PostCounts> {
        let vars = build_vars(workspace_id, search);
        let found = self
            .store
            .find_row(&build_count_query(search), vars)
            .await?;
        Ok(found.unwrap_or_default())
    }

    async fn count_posts(&self, workspace_id: Uuid, since: DateTime<Utc>) -> Result<i64> {
        let late = find_write_limit(Utc::now());
        let vars = json!({ "workspace_id": workspace_id, "since": since, "late": late });
        self.store.load_count(COUNT_POSTS, vars).await
    }

    async fn save_post(&self, post: &Post) -> Result<()> {
        let query = format!("{SAVE_POST} RETURN NONE");
        self.store.run(&query, build_post_vars(post)).await
    }

    async fn list_planned(&self, workspace_id: Uuid) -> Result<Vec<Post>> {
        let query = format!("SELECT {ROW_FIELDS} {LIST_PLANNED}");
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(&query, vars).await
    }

    async fn take_due(
        &self,
        turn: PlanTurn,
        (since, until): (DateTime<Utc>, DateTime<Utc>),
    ) -> Result<Vec<OwnedPost>> {
        let vars = json!({ "since": since, "until": until });
        self.store.load_rows(&build_due_query(turn), vars).await
    }

    async fn save_phoned(&self, post_id: Uuid, due_at: DateTime<Utc>) -> Result<()> {
        let vars = json!({ "id": post_id, "due_at": due_at });
        self.store.run(SAVE_PHONED, vars).await
    }

    async fn delete_post(&self, workspace_id: Uuid, id: Uuid) -> Result<()> {
        let vars = json!({ "id": id, "workspace_id": workspace_id });
        self.store.run(DELETE_POST, vars).await
    }
}
