use async_trait::async_trait;
use uuid::Uuid;

use super::folder::{Bookmark, BookmarkDraft, Folder, FolderDraft};
use super::port::Result;

#[async_trait]
pub trait FolderRepository: Send + Sync {
    async fn create_folder(&self, tenant_id: Uuid, draft: &FolderDraft) -> Result<Folder>;
    async fn list_folders(&self, tenant_id: Uuid) -> Result<Vec<Folder>>;
    async fn find_folder(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Folder>>;
    async fn delete_folder(&self, folder: &Folder) -> Result<()>;
    async fn save_bookmark(&self, folder: &Folder, draft: &BookmarkDraft) -> Result<Bookmark>;
    async fn list_bookmarks(&self, folder: &Folder) -> Result<Vec<Bookmark>>;
    async fn delete_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>>;
}
