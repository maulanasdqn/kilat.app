use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::update_json;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::folder_types::Bookmark;
use crate::api::folder_types::BookmarkDraft;
use crate::api::folder_types::Folder;
use crate::api::folder_types::FolderDraft;
use crate::api::folder_types::NoteDraft;
use crate::api::folder_types::SavedItem;
use crate::api::folder_types::SavedVersions;

pub async fn create_folder(name: String) -> Result<Folder, ApiError> {
    send_json("/folders", &FolderDraft { name }).await
}

pub async fn save_to_last(draft: &BookmarkDraft) -> Result<SavedItem, ApiError> {
    send_json("/bookmarks", draft).await
}

pub async fn save_all_versions(ad_id: &str) -> Result<SavedVersions, ApiError> {
    let path = format!("/ads/{ad_id}/versions/bookmarks");
    send_action(&path, ApiAction::Post).await
}

pub async fn save_bookmark(folder_id: &str, draft: &BookmarkDraft) -> Result<Bookmark, ApiError> {
    send_json(&format!("/folders/{folder_id}/bookmarks"), draft).await
}

pub async fn delete_bookmark(folder_id: &str, id: &str) -> Result<Bookmark, ApiError> {
    let path = format!("/folders/{folder_id}/bookmarks/{id}");
    send_action(&path, ApiAction::Delete).await
}

pub async fn restore_bookmark(folder_id: &str, id: &str) -> Result<Bookmark, ApiError> {
    let path = format!("/folders/{folder_id}/bookmarks/{id}/restore");
    send_action(&path, ApiAction::Post).await
}

pub async fn save_note(folder_id: &str, id: &str, note: String) -> Result<Bookmark, ApiError> {
    let path = format!("/folders/{folder_id}/bookmarks/{id}/note");
    update_json(&path, &NoteDraft { note }).await
}

pub async fn delete_folder(id: &str) -> Result<Folder, ApiError> {
    send_action(&format!("/folders/{id}"), ApiAction::Delete).await
}

pub async fn restore_folder(id: &str) -> Result<Folder, ApiError> {
    send_action(&format!("/folders/{id}/restore"), ApiAction::Post).await
}

pub async fn set_share(id: &str, is_open: bool) -> Result<Folder, ApiError> {
    let action = if is_open {
        ApiAction::Put
    } else {
        ApiAction::Delete
    };
    send_action(&format!("/folders/{id}/share"), action).await
}
