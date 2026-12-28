use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::folder::{Folder, FolderDraft};
use crate::domain::folder_port::FolderRepository;
use crate::domain::port::Result;

#[path = "added_ad_repo.rs"]
mod added_ad_repo;
#[path = "card_email_repo.rs"]
mod card_email_repo;
#[path = "card_event_repo.rs"]
mod card_event_repo;
#[path = "card_news_repo.rs"]
mod card_news_repo;
#[path = "company_repo.rs"]
mod company_repo;
#[path = "project_repo.rs"]
mod project_repo;
#[path = "project_view_repo.rs"]
mod project_view_repo;

const FOLDER_FIELDS: &str = "*, record::id(id) AS id, \
    count((SELECT id FROM bookmarks WHERE folder_id = <string>record::id($parent.id) \
        AND deleted_at IS NONE)) AS bookmark_count";

const CREATE_FOLDER: &str = "LET $saved = CREATE ONLY type::record('folders', rand::uuid::v4()) \
    SET tenant_id = $tenant_id, name = $name, created_at = time::now();";

const LAST_FOLDER: &str = "LET $rows = (SELECT <string>record::id(id) AS id, created_at \
        FROM folders WHERE tenant_id = $tenant_id AND deleted_at IS NONE); \
    LET $last = (SELECT folder_id, created_at FROM bookmarks WHERE tenant_id = $tenant_id \
        AND deleted_at IS NONE AND folder_id IN $rows.map(|$row| $row.id) \
        ORDER BY created_at DESC LIMIT 1)[0].folder_id; \
    LET $newest = (SELECT id, created_at FROM $rows ORDER BY created_at DESC LIMIT 1)[0].id; \
    LET $id = $last ?? $newest;";

pub struct SurrealFolderRepository {
    pub(super) store: SurrealStore,
}

impl SurrealFolderRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

pub(super) fn build_missing_error(kind: &str) -> crate::domain::error::DomainError {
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
            "SELECT {FOLDER_FIELDS} FROM folders WHERE tenant_id = $tenant_id \
                AND deleted_at IS NONE ORDER BY created_at DESC"
        );
        self.store
            .load_rows(&query, json!({ "tenant_id": tenant_id }))
            .await
    }

    async fn find_folder(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Folder>> {
        let query = format!(
            "SELECT {FOLDER_FIELDS} FROM type::record('folders', <uuid>$id) \
                WHERE tenant_id = $tenant_id AND deleted_at IS NONE"
        );
        let vars = json!({ "id": id, "tenant_id": tenant_id });
        self.store.find_row(&query, vars).await
    }

    async fn find_last_folder(&self, tenant_id: Uuid) -> Result<Option<Folder>> {
        let query = format!(
            "{LAST_FOLDER} IF $id {{ SELECT {FOLDER_FIELDS} \
                FROM type::record('folders', <uuid>$id) }} ELSE {{ [] }};"
        );
        self.store
            .find_row(&query, json!({ "tenant_id": tenant_id }))
            .await
    }

    async fn delete_folder(&self, folder: &Folder) -> Result<()> {
        let query = "UPDATE type::record('folders', <uuid>$id) SET deleted_at = time::now();";
        self.store.run(query, json!({ "id": folder.id })).await
    }

    async fn restore_folder(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Folder>> {
        let query = "UPDATE type::record('folders', <uuid>$id) UNSET deleted_at \
            WHERE tenant_id = $tenant_id;";
        let vars = json!({ "id": id, "tenant_id": tenant_id });
        self.store.run(query, vars).await?;
        self.find_folder(tenant_id, id).await
    }

    async fn save_share_token(&self, folder: &Folder, token: Option<&str>) -> Result<()> {
        let query = "UPDATE type::record('folders', <uuid>$id) SET share_token = $share_token;";
        let vars = json!({ "id": folder.id, "share_token": token });
        self.store.run(query, vars).await
    }

    async fn find_shared_folder(&self, token: &str) -> Result<Option<Folder>> {
        let query = format!(
            "SELECT {FOLDER_FIELDS} FROM folders WHERE share_token = $share_token \
                AND deleted_at IS NONE LIMIT 1"
        );
        self.store
            .find_row(&query, json!({ "share_token": token }))
            .await
    }
}
