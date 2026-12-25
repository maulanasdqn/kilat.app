use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::blog::{BlogLink, BlogRepository, BlogStart};
use crate::domain::port::Result;

const SAVE_LINK: &str = "UPSERT type::record('blogs', $link.workspace_id) CONTENT \
    object::extend($link, { linked_at: <datetime>$link.linked_at }) RETURN NONE";
const SET_LOST: &str = "UPDATE type::record('blogs', $link.workspace_id) SET is_lost = true \
    WHERE secret = $link.secret RETURN NONE";
const SAVE_START: &str = "CREATE type::record('blog_starts', $start.key) CONTENT \
    object::extend($start, { started_at: <datetime>$start.started_at }) RETURN NONE";

pub struct SurrealBlogRepository {
    store: SurrealStore,
}

impl SurrealBlogRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl BlogRepository for SurrealBlogRepository {
    async fn find_link(&self, workspace_id: Uuid) -> Result<Option<BlogLink>> {
        let query = "SELECT * OMIT id FROM type::record('blogs', $workspace)";
        let vars = json!({ "workspace": workspace_id });
        self.store.find_row(query, vars).await
    }

    async fn save_link(&self, link: &BlogLink) -> Result<()> {
        self.store.run(SAVE_LINK, json!({ "link": link })).await
    }

    async fn set_link_lost(&self, link: &BlogLink) -> Result<()> {
        self.store.run(SET_LOST, json!({ "link": link })).await
    }

    async fn delete_link(&self, workspace_id: Uuid) -> Result<()> {
        let query = "DELETE type::record('blogs', $workspace) RETURN NONE";
        let vars = json!({ "workspace": workspace_id });
        self.store.run(query, vars).await
    }

    async fn save_start(&self, start: &BlogStart) -> Result<()> {
        self.store.run(SAVE_START, json!({ "start": start })).await
    }

    async fn take_start(&self, key: &str) -> Result<Option<BlogStart>> {
        let query =
            "SELECT * OMIT id FROM (DELETE type::record('blog_starts', $key) RETURN BEFORE)";
        self.store.find_row(query, json!({ "key": key })).await
    }
}
