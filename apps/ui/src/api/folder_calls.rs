use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::client::ApiTarget;
use crate::api::folder_types::Bookmark;
use crate::api::folder_types::BookmarkDraft;
use crate::api::folder_types::Folder;
use crate::api::folder_types::FolderDraft;
use crate::api::session::Session;

pub async fn create_folder(session: Session, name: String) -> Result<Folder, ApiError> {
    let body = FolderDraft { name };
    send_json(
        ApiTarget::build_tenant_target(session.current(), "/folders"),
        &body,
    )
    .await
}

pub async fn save_bookmark(
    session: Session,
    folder_id: &str,
    draft: &BookmarkDraft,
) -> Result<Bookmark, ApiError> {
    let path = format!("/folders/{folder_id}/bookmarks");
    send_json(
        ApiTarget::build_tenant_target(session.current(), &path),
        draft,
    )
    .await
}

pub async fn delete_bookmark(
    session: Session,
    folder_id: &str,
    id: &str,
) -> Result<Bookmark, ApiError> {
    let path = format!("/folders/{folder_id}/bookmarks/{id}");
    send_action(
        ApiTarget::build_tenant_target(session.current(), &path),
        ApiAction::Delete,
    )
    .await
}

pub async fn delete_folder(session: Session, id: &str) -> Result<Folder, ApiError> {
    let path = format!("/folders/{id}");
    send_action(
        ApiTarget::build_tenant_target(session.current(), &path),
        ApiAction::Delete,
    )
    .await
}
