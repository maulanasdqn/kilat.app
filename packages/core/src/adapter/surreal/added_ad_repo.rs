use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealFolderRepository;
use crate::adapter::surreal::ROW_FIELDS;
use crate::domain::added_ad::{AddedAd, AddedAdRepository, AddedMark};
use crate::domain::port::Result;

const SAVE_ADDED: &str = "UPSERT type::record('added_ads', <uuid>$id) CONTENT $ad RETURN NONE;";
const LIST_MARKS: &str = "LET $ids = (SELECT VALUE <string>record::id(id) FROM added_ads); \
    LET $places = (SELECT target_id, \
        deleted_at ?? type::record('folders', <uuid>folder_id).deleted_at AS removed_at \
        FROM bookmarks WHERE target_id IN $ids AND kind = 'ad'); \
    SELECT record::id(id) AS id, image_key, updated_at, \
        $places[WHERE target_id = <string>record::id($parent.id)] AS places FROM added_ads;";
const DELETE_ADDED: &str = "LET $rows = (SELECT VALUE <string>record::id(id) FROM bookmarks \
        WHERE target_id = $id AND kind = 'ad'); \
    DELETE board_answers WHERE bookmark_id IN $rows; \
    DELETE bookmarks WHERE target_id = $id AND kind = 'ad'; \
    DELETE techniques WHERE ad_id = $id; \
    DELETE type::record('added_ads', <uuid>$id);";

#[async_trait]
impl AddedAdRepository for SurrealFolderRepository {
    async fn save_added(&self, ad: &AddedAd) -> Result<()> {
        let mut row = json!(ad);
        if let Some(fields) = row.as_object_mut() {
            fields.remove("id");
        }
        let vars = json!({ "id": ad.id, "ad": row });
        self.store.run(SAVE_ADDED, vars).await
    }

    async fn find_added(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<AddedAd>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record('added_ads', <uuid>$id) \
             WHERE workspace_id = $workspace_id"
        );
        let vars = json!({ "id": id, "workspace_id": workspace_id });
        self.store.find_row(&query, vars).await
    }

    async fn list_marks(&self) -> Result<Vec<AddedMark>> {
        self.store.load_rows(LIST_MARKS, json!({})).await
    }

    async fn delete_added(&self, id: Uuid) -> Result<()> {
        self.store.run(DELETE_ADDED, json!({ "id": id })).await
    }
}
