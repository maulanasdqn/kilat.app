use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::header::{HeaderName, CACHE_CONTROL};
use axum::response::{IntoResponse, Response};
use axum::Json;
use kilat_core::domain::board_answer::{AnswerKind, BoardAnswer};
use kilat_core::domain::bookmark::{Bookmark, BookmarkKind};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::folder::Folder;
use kilat_core::domain::marketing::Ad;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::boards::load_items;
use crate::http::error::ApiResult;
use crate::http::AppState;

const LINK_CLOSED: &str = "This link does not work any more. Ask for a new link.";
const PRIVATE_HEADERS: [(HeaderName, &str); 2] = [
    (HeaderName::from_static("x-robots-tag"), "noindex, nofollow"),
    (CACHE_CONTROL, "no-store"),
];

#[derive(Deserialize, utoipa::IntoParams)]
pub struct VisitorQuery {
    pub visitor_id: Option<Uuid>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SharedItem {
    pub id: Uuid,
    pub kind: BookmarkKind,
    pub title: String,
    pub image_url: Option<String>,
    pub image_key: Option<String>,
    pub ad: Option<Ad>,
    pub note: Option<String>,
    pub is_liked: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SharedBoard {
    pub name: String,
    pub brand_name: String,
    pub items: Vec<SharedItem>,
}

pub async fn find_open_folder(state: &AppState, token: &str) -> ApiResult<Folder> {
    let boards = &state.marketing.boards;
    let closed = || DomainError::NotFound(LINK_CLOSED.to_string());
    if !boards.is_share_open || token.is_empty() {
        return Err(closed().into());
    }
    let found = boards.folders.find_shared_folder(token).await?;
    Ok(found.ok_or_else(closed)?)
}

fn is_liked(answers: &[BoardAnswer], bookmark_id: Uuid, visitor_id: Option<Uuid>) -> bool {
    answers.iter().any(|answer| {
        answer.kind == AnswerKind::Like
            && answer.bookmark_id == bookmark_id
            && Some(answer.visitor_id) == visitor_id
    })
}

fn build_shared_item(item: Bookmark, is_liked: bool) -> SharedItem {
    SharedItem {
        id: item.id,
        kind: item.details.kind,
        title: item.details.title,
        image_url: item.details.image_url,
        image_key: item.image_key,
        ad: item.ad.map(|ad| Ad {
            tenant_id: Uuid::nil(),
            ..ad
        }),
        note: item.note,
        is_liked,
    }
}

#[utoipa::path(get, path = "/api/v1/shared/{token}", tag = "Folders",
    params(("token" = String, Path, description = "The secret part of the link"), VisitorQuery),
    responses((status = 200, body = SharedBoard), (status = 404, description = "Not found")))]
pub async fn find_shared_board(
    State(state): State<Arc<AppState>>,
    Path(token): Path<String>,
    Query(query): Query<VisitorQuery>,
) -> ApiResult<Response> {
    let folder = find_open_folder(&state, &token).await?;
    let catalog_id = state.accounts.catalog_id.unwrap_or(folder.tenant_id);
    let brand = state.marketing.brands.find_brand(folder.tenant_id).await?;
    let answers = state
        .marketing
        .boards
        .answers
        .list_answers(folder.id)
        .await?;
    let items = load_items(&state, catalog_id, &folder).await?;
    let build = |item: Bookmark| {
        let is_liked = is_liked(&answers, item.id, query.visitor_id);
        build_shared_item(item, is_liked)
    };
    let board = SharedBoard {
        name: folder.name,
        brand_name: brand.details.name,
        items: items.into_iter().map(build).collect(),
    };
    Ok((PRIVATE_HEADERS, Json(board)).into_response())
}
