use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::folder_repo::{build_missing_error, SurrealFolderRepository};
use super::ROW_FIELDS;
use crate::domain::bookmark::{Bookmark, BookmarkCopy, SavedRef};
use crate::domain::folder::Folder;
use crate::domain::folder_port::BookmarkRepository;
use crate::domain::port::Result;

const SAVE_BOOKMARK: &str = "LET $found = (SELECT id, deleted_at FROM bookmarks \
        WHERE folder_id = $folder_id AND kind = $copy.kind \
        AND target_id = $copy.target_id LIMIT 1)[0]; \
    LET $is_new = $found IS NONE OR $found.deleted_at != NONE; \
    LET $saved = UPSERT ONLY ($found.id ?? type::record('bookmarks', rand::uuid::v4())) SET \
        folder_id = $folder_id, tenant_id = $tenant_id, kind = $copy.kind, \
        target_id = $copy.target_id, title = $copy.title, image_url = $copy.image_url, \
        image_key = $copy.image_key, link = $copy.link, ad = $copy.ad, \
        note = IF $is_new THEN NONE ELSE note END, \
        created_at = IF $is_new THEN time::now() ELSE created_at END, deleted_at = NONE;";

const LIST_SAVED: &str = "LET $folders = (SELECT VALUE <string>record::id(id) FROM folders \
        WHERE tenant_id = $tenant_id AND deleted_at IS NONE); \
    SELECT record::id(id) AS id, folder_id, kind, target_id FROM bookmarks \
        WHERE tenant_id = $tenant_id AND deleted_at IS NONE AND folder_id IN $folders;";

impl SurrealFolderRepository {
    async fn find_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record('bookmarks', <uuid>$id) \
                WHERE folder_id = $folder_id AND deleted_at IS NONE"
        );
        let vars = json!({ "id": id, "folder_id": folder.id });
        self.store.find_row(&query, vars).await
    }
}

#[async_trait]
impl BookmarkRepository for SurrealFolderRepository {
    async fn save_bookmark(&self, folder: &Folder, copy: &BookmarkCopy) -> Result<Bookmark> {
        let query = format!("{SAVE_BOOKMARK} SELECT {ROW_FIELDS} FROM ONLY $saved.id;");
        let vars = json!({ "folder_id": folder.id, "tenant_id": folder.tenant_id, "copy": copy });
        let saved = self.store.find_row(&query, vars).await?;
        saved.ok_or_else(|| build_missing_error("bookmark"))
    }

    async fn list_bookmarks(&self, folder: &Folder) -> Result<Vec<Bookmark>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM bookmarks WHERE folder_id = $folder_id \
                AND deleted_at IS NONE ORDER BY created_at DESC"
        );
        self.store
            .load_rows(&query, json!({ "folder_id": folder.id }))
            .await
    }

    async fn list_saved(&self, tenant_id: Uuid) -> Result<Vec<SavedRef>> {
        self.store
            .load_rows(LIST_SAVED, json!({ "tenant_id": tenant_id }))
            .await
    }

    async fn delete_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>> {
        let found = self.find_bookmark(folder, id).await?;
        if found.is_some() {
            let query = "UPDATE type::record('bookmarks', <uuid>$id) SET deleted_at = time::now()";
            self.store.run(query, json!({ "id": id })).await?;
        }
        Ok(found)
    }

    async fn restore_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>> {
        let query = "UPDATE type::record('bookmarks', <uuid>$id) UNSET deleted_at \
            WHERE folder_id = $folder_id";
        let vars = json!({ "id": id, "folder_id": folder.id });
        self.store.run(query, vars).await?;
        self.find_bookmark(folder, id).await
    }

    async fn save_note(&self, bookmark: &Bookmark, note: Option<&str>) -> Result<()> {
        let query = "UPDATE type::record('bookmarks', <uuid>$id) SET note = $note";
        let vars = json!({ "id": bookmark.id, "note": note });
        self.store.run(query, vars).await
    }

    async fn save_bookmark_image(&self, id: Uuid, key: &str) -> Result<()> {
        let query = "UPDATE type::record('bookmarks', <uuid>$id) SET image_key = $key";
        self.store.run(query, json!({ "id": id, "key": key })).await
    }
}
