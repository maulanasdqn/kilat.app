use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::folder_types::Bookmark;
use crate::api::folder_types::BookmarkDraft;
use crate::api::folder_types::Folder;
use crate::api::folder_types::FolderDraft;

pub async fn create_folder(name: String) -> Result<Folder, ApiError> {
    send_json("/folders", &FolderDraft { name }).await
}

pub async fn save_bookmark(folder_id: &str, draft: &BookmarkDraft) -> Result<Bookmark, ApiError> {
    send_json(&format!("/folders/{folder_id}/bookmarks"), draft).await
}

pub async fn delete_bookmark(folder_id: &str, id: &str) -> Result<Bookmark, ApiError> {
    let path = format!("/folders/{folder_id}/bookmarks/{id}");
    send_action(&path, ApiAction::Delete).await
}

pub async fn delete_folder(id: &str) -> Result<Folder, ApiError> {
    send_action(&format!("/folders/{id}"), ApiAction::Delete).await
}
