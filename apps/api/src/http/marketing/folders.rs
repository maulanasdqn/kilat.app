use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::folder::{
    validate_bookmark_draft, validate_folder_draft, Bookmark, BookmarkDraft, Folder, FolderDraft,
};
use uuid::Uuid;

use super::build_missing_error;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

async fn find_owned_folder(state: &AppState, tenant_id: Uuid, id: Uuid) -> ApiResult<Folder> {
    let folder = state.marketing.folders.find_folder(tenant_id, id).await?;
    folder.ok_or_else(|| build_missing_error("folder", id).into())
}

#[utoipa::path(get, path = "/api/v1/folders", tag = "Folders", security(("api_key" = [])),
    responses((status = 200, body = [Folder])))]
pub async fn list_folders(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<Folder>>> {
    Ok(Json(
        state
            .marketing
            .folders
            .list_folders(member.workspace_id)
            .await?,
    ))
}

#[utoipa::path(post, path = "/api/v1/folders", tag = "Folders", security(("api_key" = [])),
    request_body = FolderDraft,
    responses((status = 201, body = Folder), (status = 400, description = "Bad name")))]
pub async fn create_folder(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Json(draft): Json<FolderDraft>,
) -> ApiResult<(StatusCode, Json<Folder>)> {
    let draft = validate_folder_draft(&draft)?;
    let folder = state
        .marketing
        .folders
        .create_folder(member.workspace_id, &draft)
        .await?;
    Ok((StatusCode::CREATED, Json(folder)))
}

#[utoipa::path(delete, path = "/api/v1/folders/{id}", tag = "Folders",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Folder ID")),
    responses((status = 200, body = Folder, description = "The deleted folder"),
               (status = 404, description = "Not found")))]
pub async fn delete_folder(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Folder>> {
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    state.marketing.folders.delete_folder(&folder).await?;
    Ok(Json(folder))
}

#[utoipa::path(get, path = "/api/v1/folders/{id}/bookmarks", tag = "Folders",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Folder ID")),
    responses((status = 200, body = [Bookmark]), (status = 404, description = "Not found")))]
pub async fn list_bookmarks(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<Bookmark>>> {
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    Ok(Json(state.marketing.folders.list_bookmarks(&folder).await?))
}

#[utoipa::path(post, path = "/api/v1/folders/{id}/bookmarks", tag = "Folders",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Folder ID")),
    request_body = BookmarkDraft,
    responses((status = 200, body = Bookmark), (status = 404, description = "Not found")))]
pub async fn save_bookmark(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(draft): Json<BookmarkDraft>,
) -> ApiResult<Json<Bookmark>> {
    let draft = validate_bookmark_draft(&draft)?;
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    Ok(Json(
        state
            .marketing
            .folders
            .save_bookmark(&folder, &draft)
            .await?,
    ))
}

#[utoipa::path(delete, path = "/api/v1/folders/{id}/bookmarks/{bookmark_id}", tag = "Folders",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Folder ID"),
           ("bookmark_id" = Uuid, Path, description = "Bookmark ID")),
    responses((status = 200, body = Bookmark, description = "The deleted bookmark"),
               (status = 404, description = "Not found")))]
pub async fn delete_bookmark(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, bookmark_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Bookmark>> {
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    let removed = state
        .marketing
        .folders
        .delete_bookmark(&folder, bookmark_id)
        .await?;
    removed
        .map(Json)
        .ok_or_else(|| build_missing_error("bookmark", bookmark_id).into())
}
