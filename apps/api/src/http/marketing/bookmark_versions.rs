use std::collections::HashSet;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::bookmark::{Bookmark, BookmarkCopy, BookmarkKind, SavedRef};
use kilat_core::domain::folder::Folder;
use kilat_core::domain::marketing::Ad;
use serde::Serialize;
use uuid::Uuid;

use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::bookmark_save::{load_last_board, save_to_folder};
use crate::http::marketing::build_missing_error;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct SavedVersions {
    pub folder: Folder,
    pub bookmarks: Vec<Bookmark>,
    pub saved_before: usize,
}

fn list_unsaved_versions(versions: Vec<Ad>, saved: &[SavedRef]) -> Vec<Ad> {
    let saved_ads: HashSet<Uuid> = saved
        .iter()
        .filter(|row| row.kind == BookmarkKind::Ad)
        .map(|row| row.target_id)
        .collect();
    versions
        .into_iter()
        .filter(|ad| !saved_ads.contains(&ad.id))
        .collect()
}

#[utoipa::path(post, path = "/api/v1/ads/{id}/versions/bookmarks", tag = "Folders",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Ad ID")),
    responses((status = 200, body = SavedVersions, description = "Saved to the last board"),
               (status = 404, description = "Not found")))]
pub async fn save_all_versions(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<SavedVersions>> {
    let catalog_id = member.build_reader()?.catalog_id;
    let repository = &state.marketing.repository;
    let versions = repository.list_versions(catalog_id, id).await?;
    if versions.is_empty() {
        return Err(build_missing_error("ad", id).into());
    }
    let total = versions.len();
    let saved = state
        .marketing
        .boards
        .bookmarks
        .list_saved(member.workspace_id)
        .await?;
    let unsaved = list_unsaved_versions(versions, &saved);
    let saved_before = total - unsaved.len();
    let folder = load_last_board(&state, member.workspace_id).await?;
    let mut bookmarks = Vec::with_capacity(unsaved.len());
    for ad in unsaved {
        let copy = BookmarkCopy::build_ad(ad);
        bookmarks.push(save_to_folder(&state, &folder, &copy).await?);
    }
    Ok(Json(SavedVersions {
        folder,
        bookmarks,
        saved_before,
    }))
}
