use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::board_answer::BoardAnswer;
use kilat_core::domain::bookmark::Bookmark;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::folder::Folder;
use kilat_core::domain::folder_port::{AnswerRepository, BookmarkRepository, FolderRepository};
use kilat_core::infrastructure::rate_window::RateWindow;
use kilat_core::infrastructure::secret_token::build_secret_token;
use serde::Serialize;
use uuid::Uuid;

use super::build_missing_error;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const ANSWER_WINDOW: Duration = Duration::from_secs(15 * 60);
const SHARE_CLOSED: &str = "You cannot share a board yet. Try again later.";

pub struct BoardState {
    pub folders: Arc<dyn FolderRepository>,
    pub bookmarks: Arc<dyn BookmarkRepository>,
    pub answers: Arc<dyn AnswerRepository>,
    pub is_share_open: bool,
    pub tries: RateWindow,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BoardPage {
    pub folder: Folder,
    pub items: Vec<Bookmark>,
    pub answers: Vec<BoardAnswer>,
    pub can_share: bool,
}

impl BoardState {
    pub fn build<R>(repository: &Arc<R>, is_share_open: bool) -> Self
    where
        R: FolderRepository + BookmarkRepository + AnswerRepository + 'static,
    {
        Self {
            folders: repository.clone(),
            bookmarks: repository.clone(),
            answers: repository.clone(),
            is_share_open,
            tries: RateWindow::new(ANSWER_WINDOW),
        }
    }
}

pub async fn find_owned_folder(state: &AppState, tenant_id: Uuid, id: Uuid) -> ApiResult<Folder> {
    let folder = state
        .marketing
        .boards
        .folders
        .find_folder(tenant_id, id)
        .await?;
    folder.ok_or_else(|| build_missing_error("folder", id).into())
}

pub async fn load_items(
    state: &AppState,
    catalog_id: Uuid,
    folder: &Folder,
) -> ApiResult<Vec<Bookmark>> {
    let mut items = state
        .marketing
        .boards
        .bookmarks
        .list_bookmarks(folder)
        .await?;
    let ids: Vec<Uuid> = items
        .iter()
        .filter_map(|item| item.ad.as_ref().map(|_| item.details.target_id))
        .collect();
    let mut ads = state
        .marketing
        .repository
        .find_ads(catalog_id, &ids)
        .await?;
    for item in items.iter_mut().filter(|item| item.ad.is_some()) {
        let place = ads.iter().position(|ad| ad.id == item.details.target_id);
        item.set_ad(place.map(|place| ads.swap_remove(place)));
    }
    Ok(items)
}

#[utoipa::path(get, path = "/api/v1/folders/{id}", tag = "Folders", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Folder ID")),
    responses((status = 200, body = BoardPage), (status = 404, description = "Not found")))]
pub async fn find_board(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<BoardPage>> {
    let catalog_id = member.build_reader()?.catalog_id;
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    let boards = &state.marketing.boards;
    Ok(Json(BoardPage {
        items: load_items(&state, catalog_id, &folder).await?,
        answers: boards.answers.list_answers(folder.id).await?,
        can_share: boards.is_share_open,
        folder,
    }))
}

#[utoipa::path(put, path = "/api/v1/folders/{id}/share", tag = "Folders",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Folder ID")),
    responses((status = 200, body = Folder), (status = 403, description = "Sharing is closed"),
               (status = 404, description = "Not found")))]
pub async fn open_share(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Folder>> {
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    let boards = &state.marketing.boards;
    if !boards.is_share_open {
        return Err(DomainError::Forbidden(SHARE_CLOSED.to_string()).into());
    }
    member.validate_confirmed()?;
    if folder.share_token.is_some() {
        return Ok(Json(folder));
    }
    let token = build_secret_token();
    boards
        .folders
        .save_share_token(&folder, Some(&token))
        .await?;
    Ok(Json(Folder {
        share_token: Some(token),
        ..folder
    }))
}

#[utoipa::path(delete, path = "/api/v1/folders/{id}/share", tag = "Folders",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Folder ID")),
    responses((status = 200, body = Folder), (status = 404, description = "Not found")))]
pub async fn close_share(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Folder>> {
    let folder = find_owned_folder(&state, member.workspace_id, id).await?;
    let folders = &state.marketing.boards.folders;
    folders.save_share_token(&folder, None).await?;
    Ok(Json(Folder {
        share_token: None,
        ..folder
    }))
}
