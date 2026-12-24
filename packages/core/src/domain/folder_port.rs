use async_trait::async_trait;
use uuid::Uuid;

use super::board_answer::{AnswerDraft, BoardAnswer};
use super::bookmark::{Bookmark, BookmarkCopy, SavedRef};
use super::folder::{Folder, FolderDraft};
use super::port::Result;

#[async_trait]
pub trait FolderRepository: Send + Sync {
    async fn create_folder(&self, tenant_id: Uuid, draft: &FolderDraft) -> Result<Folder>;
    async fn list_folders(&self, tenant_id: Uuid) -> Result<Vec<Folder>>;
    async fn find_folder(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Folder>>;
    async fn find_last_folder(&self, tenant_id: Uuid) -> Result<Option<Folder>>;
    async fn delete_folder(&self, folder: &Folder) -> Result<()>;
    async fn restore_folder(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Folder>>;
    async fn save_share_token(&self, folder: &Folder, token: Option<&str>) -> Result<()>;
    async fn find_shared_folder(&self, token: &str) -> Result<Option<Folder>>;
}

#[async_trait]
pub trait BookmarkRepository: Send + Sync {
    async fn save_bookmark(&self, folder: &Folder, copy: &BookmarkCopy) -> Result<Bookmark>;
    async fn list_bookmarks(&self, folder: &Folder) -> Result<Vec<Bookmark>>;
    async fn list_saved(&self, tenant_id: Uuid) -> Result<Vec<SavedRef>>;
    async fn delete_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>>;
    async fn restore_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>>;
    async fn save_note(&self, bookmark: &Bookmark, note: Option<&str>) -> Result<()>;
    async fn save_bookmark_image(&self, id: Uuid, key: &str) -> Result<()>;
}

#[async_trait]
pub trait AnswerRepository: Send + Sync {
    async fn save_answer(&self, draft: &AnswerDraft) -> Result<()>;
    async fn delete_like(&self, bookmark_id: Uuid, visitor_id: Uuid) -> Result<()>;
    async fn list_answers(&self, folder_id: Uuid) -> Result<Vec<BoardAnswer>>;
}
