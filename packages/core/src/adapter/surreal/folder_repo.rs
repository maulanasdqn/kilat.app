use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::{SurrealStore, ROW_FIELDS};
use crate::domain::folder::{Bookmark, BookmarkDraft, Folder, FolderDraft};
use crate::domain::folder_port::FolderRepository;
use crate::domain::port::Result;

const FOLDER_FIELDS: &str = "*, record::id(id) AS id, \
    count((SELECT id FROM bookmarks WHERE folder_id = <string>record::id($parent.id))) \
    AS bookmark_count";

const CREATE_FOLDER: &str = "LET $saved = CREATE ONLY type::record('folders', rand::uuid::v4()) \
    SET tenant_id = $tenant_id, name = $name, created_at = time::now();";

const SAVE_BOOKMARK: &str = "LET $found = (SELECT VALUE id FROM bookmarks \
        WHERE folder_id = $folder_id AND kind = $draft.kind \
        AND target_id = $draft.target_id LIMIT 1)[0]; \
    LET $saved = UPSERT ONLY ($found ?? type::record('bookmarks', rand::uuid::v4())) SET \
        folder_id = $folder_id, tenant_id = $tenant_id, kind = $draft.kind, \
        target_id = $draft.target_id, title = $draft.title, image_url = $draft.image_url, \
        link = $draft.link, created_at = created_at ?? time::now();";

pub struct SurrealFolderRepository {
    store: SurrealStore,
}

impl SurrealFolderRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

fn build_missing_error(kind: &str) -> crate::domain::error::DomainError {
    anyhow::anyhow!("SurrealDB returned no {kind} row.").into()
}

#[async_trait]
impl FolderRepository for SurrealFolderRepository {
    async fn create_folder(&self, tenant_id: Uuid, draft: &FolderDraft) -> Result<Folder> {
        let query = format!("{CREATE_FOLDER} SELECT {FOLDER_FIELDS} FROM ONLY $saved.id;");
        let vars = json!({ "tenant_id": tenant_id, "name": draft.name });
        let saved = self.store.find_row(&query, vars).await?;
        saved.ok_or_else(|| build_missing_error("folder"))
    }

    async fn list_folders(&self, tenant_id: Uuid) -> Result<Vec<Folder>> {
        let query = format!(
            "SELECT {FOLDER_FIELDS} FROM folders WHERE tenant_id = $tenant_id ORDER BY created_at DESC"
        );
        self.store
            .load_rows(&query, json!({ "tenant_id": tenant_id }))
            .await
    }

    async fn find_folder(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Folder>> {
        let query = format!(
            "SELECT {FOLDER_FIELDS} FROM type::record('folders', <uuid>$id) WHERE tenant_id = $tenant_id"
        );
        let vars = json!({ "id": id, "tenant_id": tenant_id });
        self.store.find_row(&query, vars).await
    }

    async fn delete_folder(&self, folder: &Folder) -> Result<()> {
        let query = "DELETE bookmarks WHERE folder_id = $folder_id; \
            DELETE type::record('folders', <uuid>$folder_id);";
        self.store
            .run(query, json!({ "folder_id": folder.id }))
            .await
    }

    async fn save_bookmark(&self, folder: &Folder, draft: &BookmarkDraft) -> Result<Bookmark> {
        let query = format!("{SAVE_BOOKMARK} SELECT {ROW_FIELDS} FROM ONLY $saved.id;");
        let vars = json!({ "folder_id": folder.id, "tenant_id": folder.tenant_id, "draft": draft });
        let saved = self.store.find_row(&query, vars).await?;
        saved.ok_or_else(|| build_missing_error("bookmark"))
    }

    async fn list_bookmarks(&self, folder: &Folder) -> Result<Vec<Bookmark>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM bookmarks WHERE folder_id = $folder_id ORDER BY created_at DESC"
        );
        self.store
            .load_rows(&query, json!({ "folder_id": folder.id }))
            .await
    }

    async fn delete_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record('bookmarks', <uuid>$id) WHERE folder_id = $folder_id"
        );
        let vars = json!({ "id": id, "folder_id": folder.id });
        let found: Option<Bookmark> = self.store.find_row(&query, vars.clone()).await?;
        if found.is_some() {
            let delete = "DELETE type::record('bookmarks', <uuid>$id) WHERE folder_id = $folder_id";
            self.store.run(delete, vars).await?;
        }
        Ok(found)
    }
}
