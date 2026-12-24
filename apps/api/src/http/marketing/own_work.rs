use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::bookmark::BookmarkKind;
use kilat_core::domain::brand_news::{BrandNews, NewsState};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostState};
use serde::Serialize;

use super::brand_week::load_new_brands;
use super::credits::{find_credits, PLANS_CLOSED};
use super::plan_end::has_open_ads;
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct WorkImage {
    pub image_key: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct RivalNews {
    pub brand: String,
    pub ad_count: usize,
    pub image: Option<WorkImage>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct OwnWork {
    pub posts: usize,
    pub used_posts: usize,
    pub saved_ads: usize,
    pub planned: Vec<DateTime<Utc>>,
    pub image: Option<WorkImage>,
    pub news: Option<RivalNews>,
    pub has_open_ads: bool,
}

fn is_used(post: &Post) -> bool {
    post.used_at.is_some() || !post.posted.is_empty()
}

fn build_post_image(post: &Post) -> Option<WorkImage> {
    let product = &post.product;
    let has_image = product.image_key.is_some() || product.image_url.is_some();
    has_image.then(|| WorkImage {
        image_key: product.image_key.clone(),
        image_url: product.image_url.clone(),
    })
}

fn build_news(row: BrandNews) -> RivalNews {
    RivalNews {
        brand: row.brand,
        ad_count: row.ad_count,
        image: row.ad.map(|ad| WorkImage {
            image_key: ad.image_key,
            image_url: ad.details.image_url,
        }),
    }
}

fn list_planned_times(posts: &[Post], now: DateTime<Utc>) -> Vec<DateTime<Utc>> {
    let plans = posts.iter().filter_map(|post| post.plan.as_ref());
    let mut times: Vec<_> = plans.map(|plan| plan.goes_out_at).collect();
    times.retain(|time| *time > now);
    times.sort_unstable();
    times
}

async fn find_news(state: &AppState, reader: CatalogReader) -> Option<RivalNews> {
    let rows = load_new_brands(state, reader).await;
    let rows = rows
        .inspect_err(
            |error| tracing::warn!(error = %error.0, "The news of the competitors was not read."),
        )
        .ok()?;
    let found = rows.into_iter().filter(|row| row.state == NewsState::New);
    found.max_by_key(|row| row.ad_count).map(build_news)
}

#[utoipa::path(get, path = "/api/v1/credits/work", tag = "Plans", security(("api_key" = [])),
    responses((status = 200, body = OwnWork, description = "The work of the person, and the news of one competitor")))]
pub async fn find_own_work(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<OwnWork>> {
    find_credits(&state, &member).ok_or_else(|| DomainError::NotFound(PLANS_CLOSED.to_string()))?;
    let (marketing, workspace_id) = (&state.marketing, member.workspace_id);
    let service = marketing.posts.find_service()?;
    let (mut posts, saved, has_open_ads) = tokio::try_join!(
        service.posts.list_posts(workspace_id),
        marketing.boards.bookmarks.list_saved(workspace_id),
        has_open_ads(&state, &member),
    )?;
    let reader = CatalogReader(member.build_reader()?);
    let news = find_news(&state, reader).await;
    posts.retain(|post| post.state == PostState::Ready);
    Ok(Json(OwnWork {
        posts: posts.len(),
        used_posts: posts.iter().filter(|post| is_used(post)).count(),
        saved_ads: saved
            .iter()
            .filter(|row| row.kind == BookmarkKind::Ad)
            .count(),
        planned: list_planned_times(&posts, Utc::now()),
        image: posts.iter().find_map(build_post_image),
        news,
        has_open_ads,
    }))
}
