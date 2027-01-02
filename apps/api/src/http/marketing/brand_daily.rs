use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::brand_profile::BrandProfile;
use kilat_core::domain::daily_search::{
    build_daily_part, find_awake_start, find_look_start, WatchedBrand,
};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::meta_page::{find_facebook_handle, ShopPage};
use kilat_core::domain::shop::{Shop, ShopReader};
use kilat_core::domain::shop_watch::{build_shop_watch, remove_shop_follows};
use kilat_core::domain::source_search::{
    SearchTopic, DAILY_PRIORITY, PERSON_PRIORITY, SEARCH_TRIES,
};
use kilat_core::domain::tiktok_profile::find_tiktok_handle;
use kilat_sources::collect::CollectRequest;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::source_start::{start_source, SearchStart};
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::AppState;

const DEFAULT_PART: usize = 20;
const MAX_PART: usize = 100;
const DAILY_FOLLOWS: i64 = 20;
const CATALOG_ONLY: &str = "Only the tenant that owns the catalog can start the daily list.";

#[derive(Deserialize, utoipa::IntoParams)]
pub struct DailyQuery {
    pub limit: Option<usize>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct DailyView {
    pub started: usize,
    pub left: usize,
}

pub async fn start_topics(
    state: &AppState,
    catalog_id: Uuid,
    (topics, priority): (&[SearchTopic], i16),
) -> Result<usize, DomainError> {
    let start = SearchStart {
        priority,
        tries: SEARCH_TRIES,
    };
    let mut started = 0;
    for topic in topics.iter().filter(|topic| topic.is_valid()) {
        let request = CollectRequest::build_from_topic(topic)?;
        started += usize::from(start_source(state, catalog_id, (&request, start)).await?);
    }
    Ok(started)
}

async fn find_shop_page(state: &AppState, shop: &Shop) -> Result<ShopPage, DomainError> {
    let stack = shop.details.stack.as_ref();
    let socials = stack
        .map(|stack| stack.socials.as_slice())
        .unwrap_or_default();
    let handle = find_facebook_handle(socials);
    let tiktok_handle = find_tiktok_handle(socials);
    let page_id = match handle.as_deref() {
        Some(handle) => state.marketing.shops.find_meta_page(handle).await?,
        None => None,
    };
    Ok(ShopPage {
        handle,
        page_id,
        tiktok_handle,
    })
}

async fn load_shop_watches(
    state: &AppState,
    catalog_id: Uuid,
) -> Result<(Vec<WatchedBrand>, Vec<String>), DomainError> {
    let shops = &state.marketing.shops;
    let (mut watches, mut names) = (Vec::new(), Vec::new());
    for domain in shops.list_tracked_domains(catalog_id).await? {
        let Some(shop) = shops.find_shop_domain(catalog_id, &domain).await? else {
            continue;
        };
        let page = find_shop_page(state, &shop).await?;
        watches.extend(build_shop_watch(&shop, &page));
        names.push(shop.details.name);
    }
    Ok((watches, names))
}

#[utoipa::path(post, path = "/api/v1/collect/brands", tag = "Marketing",
    security(("api_key" = [])), params(DailyQuery),
    responses((status = 200, body = DailyView,
                  description = "Starts the next part of the daily list. Repeat until left is 0"),
              (status = 403, description = "The tenant does not own the catalog")))]
pub async fn start_daily_part(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<DailyQuery>,
) -> ApiResult<Json<DailyView>> {
    let catalog_id = tenant.0.id;
    if state.accounts.catalog_id.is_some_and(|id| id != catalog_id) {
        return Err(DomainError::Forbidden(CATALOG_ONLY.to_string()).into());
    }
    let now = Utc::now();
    let marketing = &state.marketing;
    let searches = &marketing.brand_state.searches;
    let (mut brands, done, (shops, shop_names)) = tokio::try_join!(
        marketing.brands.list_watched(find_awake_start(now)),
        searches.list_started(catalog_id, find_look_start(now)),
        load_shop_watches(&state, catalog_id),
    )?;
    remove_shop_follows(&mut brands, &shop_names);
    brands.extend(shops);
    let limit = query.limit.unwrap_or(DEFAULT_PART).min(MAX_PART);
    let part = build_daily_part(&brands, (done, &marketing.brand_state.switch), limit);
    let start = (part.topics.as_slice(), DAILY_PRIORITY);
    let started = start_topics(&state, catalog_id, start).await?;
    Ok(Json(DailyView {
        started,
        left: part.left,
    }))
}

async fn try_start_follow(
    state: &AppState,
    reader: ShopReader,
    name: &str,
) -> Result<(), DomainError> {
    let marketing = &state.marketing;
    let watched = marketing.brands.find_watched(reader.workspace_id).await?;
    let topics = watched.list_name_topics(name);
    let day = Utc::now().date_naive();
    let key = format!("{}:follows:{day}", reader.workspace_id);
    let searches = &marketing.brand_state.searches;
    if topics.is_empty() || !searches.try_take_slot(&key, DAILY_FOLLOWS).await? {
        return Ok(());
    }
    let start = (topics.as_slice(), PERSON_PRIORITY);
    start_topics(state, reader.catalog_id, start).await?;
    Ok(())
}

pub async fn start_follow(state: &AppState, reader: ShopReader, name: &str) {
    if let Err(error) = try_start_follow(state, reader, name).await {
        tracing::warn!(workspace_id = %reader.workspace_id, %error, "The look for a brand did not start.");
    }
}

async fn try_open(
    state: &AppState,
    reader: ShopReader,
    profile: &BrandProfile,
) -> Result<(), DomainError> {
    let now = Utc::now();
    let brands = &state.marketing.brands;
    if !profile.is_new_visit(now) {
        return Ok(());
    }
    if profile.is_back(now) {
        let watched: WatchedBrand = brands.find_watched(reader.workspace_id).await?;
        let mut topics = watched.list_follow_topics();
        topics.extend(watched.list_product_topics());
        let start = (topics.as_slice(), PERSON_PRIORITY);
        start_topics(state, reader.catalog_id, start).await?;
    }
    brands.save_visit(reader.workspace_id).await
}

pub async fn open_brand(state: &AppState, reader: ShopReader, profile: &BrandProfile) {
    if let Err(error) = try_open(state, reader, profile).await {
        tracing::warn!(workspace_id = %reader.workspace_id, %error, "The visit did not save.");
    }
}
