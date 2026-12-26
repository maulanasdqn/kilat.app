use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::bookmark::{validate_note, Bookmark, NoteDraft, SavedRef};
use uuid::Uuid;

use super::boards::lost_ads::start_lost_delete;
use super::boards::{find_owned_folder, load_items};
use super::build_missing_error;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[utoipa::path(get, path = "/api/v1/bookmarks", tag = "Folders", security(("api_key" = [])),
    responses((status = 200, body = [SavedRef], description = "Each saved item and its folder")))]
pub async fn list_saved(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<SavedRef>>> {
    let bookmarks = &state.marketing.boards.bookmarks;
    Ok(Json(bookmarks.list_saved(member.workspace_id).await?))
}

#[utoipa::path(get, path = "/api/v1/folders/{id}/bookmarks", tag = "Folders",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Folder ID")),
    responses((status = 200, body = [Bookmark]), (status = 404, description = "Not found")))]
pub async fn list_bookmarks(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<Bookmark>>> {
    let catalog_id = member.build_reader()?.catalog_id;
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    Ok(Json(load_items(&state, catalog_id, &folder).await?))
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
    let bookmarks = &state.marketing.boards.bookmarks;
    let removed = bookmarks.delete_bookmark(&folder, bookmark_id).await?;
    start_lost_delete(&state);
    removed
        .map(Json)
        .ok_or_else(|| build_missing_error("bookmark", bookmark_id).into())
}

#[utoipa::path(post, path = "/api/v1/folders/{id}/bookmarks/{bookmark_id}/restore",
    tag = "Folders", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Folder ID"),
           ("bookmark_id" = Uuid, Path, description = "Bookmark ID")),
    responses((status = 200, body = Bookmark, description = "The bookmark is back"),
               (status = 404, description = "Not found")))]
pub async fn restore_bookmark(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, bookmark_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<Bookmark>> {
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    let bookmarks = &state.marketing.boards.bookmarks;
    let restored = bookmarks.restore_bookmark(&folder, bookmark_id).await?;
    restored
        .map(Json)
        .ok_or_else(|| build_missing_error("bookmark", bookmark_id).into())
}

#[utoipa::path(put, path = "/api/v1/folders/{id}/bookmarks/{bookmark_id}/note",
    tag = "Folders", security(("api_key" = [])), request_body = NoteDraft,
    params(("id" = Uuid, Path, description = "Folder ID"),
           ("bookmark_id" = Uuid, Path, description = "Bookmark ID")),
    responses((status = 200, body = Bookmark), (status = 404, description = "Not found")))]
pub async fn save_note(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, bookmark_id)): Path<(Uuid, Uuid)>,
    ValidJson(draft): ValidJson<NoteDraft>,
) -> ApiResult<Json<Bookmark>> {
    let note = validate_note(&draft)?;
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    let bookmarks = &state.marketing.boards.bookmarks;
    let rows = bookmarks.list_bookmarks(&folder).await?;
    let found = rows.into_iter().find(|row| row.id == bookmark_id);
    let bookmark = found.ok_or_else(|| build_missing_error("bookmark", bookmark_id))?;
    bookmarks.save_note(&bookmark, note.as_deref()).await?;
    Ok(Json(Bookmark { note, ..bookmark }))
}
