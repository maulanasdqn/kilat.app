use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::folder::{validate_folder_draft, Folder, FolderDraft};
use uuid::Uuid;

use super::boards::find_owned_folder;
use super::boards::lost_ads::start_lost_delete;
use super::build_missing_error;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[utoipa::path(get, path = "/api/v1/folders", tag = "Folders", security(("api_key" = [])),
    responses((status = 200, body = [Folder])))]
pub async fn list_folders(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<Folder>>> {
    let folders = &state.marketing.boards.folders;
    Ok(Json(folders.list_folders(member.workspace_id).await?))
}

#[utoipa::path(post, path = "/api/v1/folders", tag = "Folders", security(("api_key" = [])),
    request_body = FolderDraft,
    responses((status = 201, body = Folder), (status = 400, description = "Bad name")))]
pub async fn create_folder(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(draft): ValidJson<FolderDraft>,
) -> ApiResult<(StatusCode, Json<Folder>)> {
    let draft = validate_folder_draft(&draft)?;
    let folders = &state.marketing.boards.folders;
    let folder = folders.create_folder(member.workspace_id, &draft).await?;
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
    state
        .marketing
        .boards
        .folders
        .delete_folder(&folder)
        .await?;
    start_lost_delete(&state);
    Ok(Json(folder))
}

#[utoipa::path(post, path = "/api/v1/folders/{id}/restore", tag = "Folders",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Folder ID")),
    responses((status = 200, body = Folder, description = "The folder is back"),
               (status = 404, description = "Not found")))]
pub async fn restore_folder(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Folder>> {
    let folders = &state.marketing.boards.folders;
    let folder = folders.restore_folder(member.workspace_id, id).await?;
    folder
        .map(Json)
        .ok_or_else(|| build_missing_error("folder", id).into())
}
