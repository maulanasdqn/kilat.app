use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::bookmark::BookmarkKind;
use kilat_core::domain::brand_news::{BrandNews, NewsState};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostState};
use serde::Serialize;
use uuid::Uuid;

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

#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct OwnWork {
    pub posts: usize,
    pub used_posts: usize,
    pub saved_ads: usize,
    pub brands: usize,
    pub planned: Vec<DateTime<Utc>>,
    pub planned_brands: Vec<Vec<DateTime<Utc>>>,
    pub image: Option<WorkImage>,
    pub news: Option<RivalNews>,
    pub has_open_ads: bool,
}

struct BrandWork {
    posts: Vec<Post>,
    saved_ads: usize,
    planned: Vec<DateTime<Utc>>,
}

impl OwnWork {
    fn add_brand(&mut self, brand: BrandWork) {
        let posts = &brand.posts;
        self.posts += posts.len();
        self.used_posts += posts.iter().filter(|post| is_used(post)).count();
        self.saved_ads += brand.saved_ads;
        self.brands += usize::from(!posts.is_empty() || brand.saved_ads > 0);
        self.planned.extend(&brand.planned);
        if !brand.planned.is_empty() {
            self.planned_brands.push(brand.planned);
        }
        let image = self.image.take();
        self.image = image.or_else(|| posts.iter().find_map(build_post_image));
    }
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

async fn list_work_brands(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<Vec<Uuid>, DomainError> {
    let open = member.workspace_id;
    if member.role != MemberRole::Owner {
        return Ok(vec![open]);
    }
    let mut ids = state.accounts.brands.list_account_brands(open).await?;
    ids.retain(|id| *id != open);
    ids.insert(0, open);
    Ok(ids)
}

async fn load_brand_work(state: &AppState, id: Uuid) -> Result<BrandWork, DomainError> {
    let marketing = &state.marketing;
    let service = marketing.posts.find_service()?;
    let (mut posts, saved, wait) = tokio::try_join!(
        service.posts.list_posts(id),
        marketing.boards.bookmarks.list_saved(id),
        state.accounts.waits.find_brand_wait(id),
    )?;
    posts.retain(|post| post.state == PostState::Ready);
    let mut planned = list_planned_times(&posts, Utc::now());
    planned.retain(|time| wait.is_none_or(|from| *time < from));
    let ads = saved.iter().filter(|row| row.kind == BookmarkKind::Ad);
    Ok(BrandWork {
        saved_ads: ads.count(),
        planned,
        posts,
    })
}

#[utoipa::path(get, path = "/api/v1/credits/work", tag = "Plans", security(("api_key" = [])),
    responses((status = 200, body = OwnWork, description = "The work in all brands of the owner, and the news of one competitor")))]
pub async fn find_own_work(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<OwnWork>> {
    find_credits(&state, &member).ok_or_else(|| DomainError::NotFound(PLANS_CLOSED.to_string()))?;
    let has_open_ads = has_open_ads(&state, &member).await?;
    let reader = CatalogReader(member.build_reader()?);
    let news = find_news(&state, reader).await;
    let mut work = OwnWork {
        news,
        has_open_ads,
        ..OwnWork::default()
    };
    for id in list_work_brands(&state, &member).await? {
        work.add_brand(load_brand_work(&state, id).await?);
    }
    work.planned.sort_unstable();
    Ok(Json(work))
}
