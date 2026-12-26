use std::collections::BTreeSet;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use futures_util::stream::{self, StreamExt, TryStreamExt};
use kilat_core::application::work_mail::build_work_mail;
use kilat_core::domain::account::SignedIn;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::work_copy::{WorkEntry, WorkSource};
use serde::Serialize;
use uuid::Uuid;

use super::access::load_signed_in;
use super::error::ApiResult;
use super::marketing::work_files::PRIVATE_CACHE;
use super::AppState;
use crate::work_stream::WorkReader;

const MAX_DOWNLOADS: u32 = 10;
const MAX_MAILS: u32 = 3;
const SIZE_READS: usize = 16;
const WORK_PAGE: &str = "/settings/account/work";
const EMPTY_WORK: &str = "You have no posts yet.";
const CLOSED: &str = "kilat cannot send an email yet. Download the file here.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct WorkCount {
    pub posts: usize,
}

#[derive(Default, Serialize, utoipa::ToSchema)]
pub struct WorkSize {
    pub posts: usize,
    pub pictures: usize,
    pub videos: usize,
    pub carousels: usize,
    pub bytes: u64,
    pub can_mail: bool,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account/work", get(count_work))
        .route("/account/work/size", get(measure_work))
        .route("/account/work/mail", post(send_work_link))
        .route("/account/work/file", get(download_own_work))
}

async fn list_posts(state: &AppState, workspace_id: Uuid) -> Result<Vec<Post>, DomainError> {
    let service = state.marketing.posts.find_service()?;
    let mut posts = service.posts.list_posts(workspace_id).await?;
    posts.retain(Post::has_work);
    Ok(posts)
}

async fn load_posts(
    headers: &HeaderMap,
    state: &AppState,
) -> Result<(SignedIn, Vec<Post>), DomainError> {
    let signed_in = load_signed_in(headers, state).await?;
    let posts = list_posts(state, signed_in.tenant.id).await?;
    if posts.is_empty() {
        return Err(DomainError::NotFound(EMPTY_WORK.to_string()));
    }
    Ok((signed_in, posts))
}

#[utoipa::path(get, path = "/api/v1/account/work", tag = "Account",
    responses((status = 200, body = WorkCount, description = "The number of posts of the open brand")))]
pub async fn count_work(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<WorkCount>> {
    let signed_in = load_signed_in(&headers, &state).await?;
    let posts = list_posts(&state, signed_in.tenant.id).await?;
    Ok(Json(WorkCount { posts: posts.len() }))
}

async fn list_entries(
    state: &AppState,
    (workspace_id, posts): (Uuid, &[Post]),
) -> Result<Vec<WorkEntry>, DomainError> {
    let scenes = &state.marketing.post_videos.scenes;
    let (mut used, mut entries) = (BTreeSet::new(), Vec::new());
    for post in posts {
        let video = scenes.find_scenes(workspace_id, post.id).await?;
        entries.extend(post.list_work(video.as_ref(), &mut used));
    }
    Ok(entries)
}

async fn measure_entry(
    state: &AppState,
    entry: WorkEntry,
) -> Result<(WorkEntry, Option<u64>), DomainError> {
    let size = match &entry.source {
        WorkSource::Text(text) => Some(text.len() as u64),
        WorkSource::Media { key, .. } => state.marketing.media.find_size(key).await?,
    };
    Ok((entry, size))
}

#[utoipa::path(get, path = "/api/v1/account/work/size", tag = "Account",
    responses((status = 200, body = WorkSize, description = "What the file of the open brand has, and how large it is"),
              (status = 404, description = "The brand has no posts")))]
pub async fn measure_work(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<WorkSize>> {
    let (signed_in, posts) = load_posts(&headers, &state).await?;
    let entries = list_entries(&state, (signed_in.tenant.id, &posts)).await?;
    let mut size = WorkSize {
        posts: posts.len(),
        carousels: posts.iter().filter(|post| post.carousel.is_some()).count(),
        can_mail: state.accounts.has_mail,
        ..WorkSize::default()
    };
    let reads = entries
        .into_iter()
        .map(|entry| measure_entry(&state, entry));
    let mut rows = stream::iter(reads).buffer_unordered(SIZE_READS);
    while let Some((entry, found)) = rows.try_next().await? {
        let is_media = matches!(entry.source, WorkSource::Media { .. });
        if let Some(bytes) = found {
            size.bytes += bytes;
            size.videos += usize::from(is_media && entry.is_video());
            size.pictures += usize::from(is_media && !entry.is_video());
        }
    }
    Ok(Json(size))
}

#[utoipa::path(post, path = "/api/v1/account/work/mail", tag = "Account",
    responses((status = 204, description = "The person gets a link to the file by email"),
              (status = 404, description = "The brand has no posts"),
              (status = 429, description = "Too many emails in a short time"),
              (status = 503, description = "No mail server is set")))]
pub async fn send_work_link(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<StatusCode> {
    let (signed_in, _) = load_posts(&headers, &state).await?;
    if !state.accounts.has_mail {
        return Err(DomainError::NotConfigured(CLOSED.to_string()).into());
    }
    let key = format!("work-mail:{}", signed_in.person.id);
    if !state.accounts.tries.try_take(&key, MAX_MAILS) {
        return Err(DomainError::TooManyTries.into());
    }
    let workspace_id = signed_in.tenant.id;
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let service = &state.accounts.service;
    let link = service.build_page_link(&format!("/open/{workspace_id}?to={WORK_PAGE}"));
    let mail = build_work_mail((&signed_in.person.email, &link), &brand.details.name);
    service.send_mail(&mail).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(get, path = "/api/v1/account/work/file", tag = "Account",
    responses((status = 200, description = "A zip file with the words, the pictures and the videos of the open brand"),
              (status = 404, description = "The brand has no posts"),
              (status = 429, description = "Too many downloads in a short time")))]
pub async fn download_own_work(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let (signed_in, posts) = load_posts(&headers, &state).await?;
    let key = format!("work:{}", signed_in.person.id);
    if !state.accounts.tries.try_take(&key, MAX_DOWNLOADS) {
        return Err(DomainError::TooManyTries.into());
    }
    let entries = list_entries(&state, (signed_in.tenant.id, &posts)).await?;
    let reader = WorkReader::new(state.marketing.media.clone(), entries);
    let day = Utc::now().date_naive();
    let file_line = format!("attachment; filename=\"kilat-work-{day}.zip\"");
    let headers = [
        (CONTENT_TYPE, "application/zip".to_string()),
        (CONTENT_DISPOSITION, file_line),
        (CACHE_CONTROL, PRIVATE_CACHE.to_string()),
    ];
    Ok((headers, Body::from_stream(reader.stream_parts())).into_response())
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(count_work, measure_work, send_work_link, download_own_work))]
pub struct OwnFileDoc;
