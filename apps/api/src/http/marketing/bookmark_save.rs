use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::bookmark::{Bookmark, BookmarkCopy, BookmarkDraft, BookmarkKind};
use kilat_core::domain::folder::{Folder, FolderDraft};
use kilat_core::domain::media::{ImageOwner, ImageTarget};
use serde::Serialize;
use uuid::Uuid;

use super::boards::added_ads::find_open_ad;
use super::boards::find_owned_folder;
use super::build_missing_error;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const FIRST_BOARD: &str = "My ideas";

#[derive(Serialize, utoipa::ToSchema)]
pub struct SavedItem {
    pub folder: Folder,
    pub bookmark: Bookmark,
}

async fn load_copy(
    state: &AppState,
    member: &WorkspaceMember,
    draft: &BookmarkDraft,
) -> ApiResult<BookmarkCopy> {
    let catalog_id = member.build_reader()?.catalog_id;
    let catalog = &state.marketing.repository;
    let id = draft.target_id;
    Ok(match draft.kind {
        BookmarkKind::Ad => {
            let found = find_open_ad(state, member.build_reader()?, id).await?;
            BookmarkCopy::build_ad(found.ok_or_else(|| build_missing_error("ad", id))?)
        }
        BookmarkKind::Product => {
            let found = catalog.find_product(catalog_id, id).await?;
            BookmarkCopy::build_product(&found.ok_or_else(|| build_missing_error("product", id))?)
        }
        BookmarkKind::Shop => BookmarkCopy::build_plain(draft)?,
    })
}

fn find_image_target(bookmark: &Bookmark) -> Option<ImageTarget> {
    let has_copy = bookmark
        .image_key
        .as_ref()
        .is_some_and(|key| !key.is_empty());
    let kind = match bookmark.details.kind {
        BookmarkKind::Ad => ImageOwner::Ad,
        BookmarkKind::Product => ImageOwner::Product,
        BookmarkKind::Shop => return None,
    };
    let image_url = bookmark.details.image_url.clone()?;
    if has_copy || !image_url.starts_with("http") {
        return None;
    }
    Some(ImageTarget {
        kind,
        id: bookmark.details.target_id,
        image_url,
    })
}

fn start_picture_copy(state: &Arc<AppState>, bookmark: &Bookmark) {
    let Some(target) = find_image_target(bookmark) else {
        return;
    };
    let state = state.clone();
    let id = bookmark.id;
    tokio::spawn(async move {
        let saved = match state.marketing.images.save_one(&target).await {
            Ok(key) => {
                let bookmarks = &state.marketing.boards.bookmarks;
                bookmarks.save_bookmark_image(id, &key).await
            }
            Err(err) => Err(err),
        };
        if let Err(err) = saved {
            tracing::warn!(error = %err, "Did not copy the picture of a saved item.");
        }
    });
}

pub(super) async fn save_to_folder(
    state: &Arc<AppState>,
    folder: &Folder,
    copy: &BookmarkCopy,
) -> ApiResult<Bookmark> {
    let bookmarks = &state.marketing.boards.bookmarks;
    let bookmark = bookmarks.save_bookmark(folder, copy).await?;
    start_picture_copy(state, &bookmark);
    Ok(bookmark)
}

async fn find_added_place(
    state: &AppState,
    member: &WorkspaceMember,
    copy: &BookmarkCopy,
) -> ApiResult<Option<SavedItem>> {
    let boards = &state.marketing.boards;
    let id = copy.details.target_id;
    let added = boards.added.find_added(member.workspace_id, id).await?;
    let saved = boards.bookmarks.list_saved(member.workspace_id).await?;
    let place = saved.into_iter().find(|row| row.target_id == id);
    let Some(place) = place.filter(|_| added.is_some()) else {
        return Ok(None);
    };
    let folder = find_owned_folder(state, member.workspace_id, place.folder_id).await?;
    let bookmark = boards.bookmarks.save_bookmark(&folder, copy).await?;
    Ok(Some(SavedItem { folder, bookmark }))
}

pub(super) async fn load_last_board(state: &AppState, workspace_id: Uuid) -> ApiResult<Folder> {
    let folders = &state.marketing.boards.folders;
    if let Some(folder) = folders.find_last_folder(workspace_id).await? {
        return Ok(folder);
    }
    let name = FIRST_BOARD.to_string();
    Ok(folders
        .create_folder(workspace_id, &FolderDraft { name })
        .await?)
}

#[utoipa::path(post, path = "/api/v1/bookmarks", tag = "Folders", security(("api_key" = [])),
    request_body = BookmarkDraft,
    responses((status = 200, body = SavedItem, description = "Saved to the last board"),
               (status = 404, description = "Not found")))]
pub async fn save_to_last(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(draft): ValidJson<BookmarkDraft>,
) -> ApiResult<Json<SavedItem>> {
    let copy = load_copy(&state, &member, &draft).await?;
    if let Some(saved) = find_added_place(&state, &member, &copy).await? {
        return Ok(Json(saved));
    }
    let folder = load_last_board(&state, member.workspace_id).await?;
    let bookmark = save_to_folder(&state, &folder, &copy).await?;
    Ok(Json(SavedItem { folder, bookmark }))
}

#[utoipa::path(post, path = "/api/v1/folders/{id}/bookmarks", tag = "Folders",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Folder ID")),
    request_body = BookmarkDraft,
    responses((status = 200, body = Bookmark), (status = 404, description = "Not found")))]
pub async fn save_bookmark(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(draft): ValidJson<BookmarkDraft>,
) -> ApiResult<Json<Bookmark>> {
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    let copy = load_copy(&state, &member, &draft).await?;
    Ok(Json(save_to_folder(&state, &folder, &copy).await?))
}
