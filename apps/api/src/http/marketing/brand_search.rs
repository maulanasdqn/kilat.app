use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::brand_search::{SearchState, SearchTopic};
use kilat_core::domain::country::{find_country, Country};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::shop::ShopReader;
use kilat_sources::collect::{CollectRequest, CollectSource};
use serde::Serialize;
use uuid::Uuid;

use super::collect::{fetch_rows, find_tenant};
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::AppState;

const MAX_SEARCHES: i64 = 10;

#[derive(Serialize, utoipa::ToSchema)]
pub struct SearchView {
    pub product_type: String,
    pub country: Country,
    pub is_running: bool,
}

async fn fetch_ads(state: &AppState, catalog_id: Uuid, topic: &SearchTopic) -> ApiResult<bool> {
    let tenant = find_tenant(state, catalog_id).await?;
    let request = CollectRequest {
        source: CollectSource::MetaAds,
        query: topic.product_type.to_lowercase(),
        country: Some(topic.country.clone()),
    };
    Ok(fetch_rows(state, &tenant, &request).await?.is_ok())
}

async fn run_search(state: Arc<AppState>, catalog_id: Uuid, topic: SearchTopic) {
    let found = fetch_ads(&state, catalog_id, &topic).await;
    let outcome = if found.unwrap_or_default() {
        SearchState::Found
    } else {
        SearchState::Failed
    };
    let searches = &state.marketing.brand_state.searches;
    let saved = searches.save_search(catalog_id, (&topic, outcome)).await;
    if let Err(error) = saved {
        tracing::warn!(%catalog_id, %error, "The state of the search did not save.");
    }
}

async fn try_start(state: &Arc<AppState>, reader: ShopReader) -> Result<(), DomainError> {
    let marketing = &state.marketing;
    let profile = marketing.brands.find_brand(reader.workspace_id).await?;
    let topic = SearchTopic::build(&profile).filter(|_| profile.ad_searches < MAX_SEARCHES);
    let Some(topic) = topic else {
        return Ok(());
    };
    let searches = &marketing.brand_state.searches;
    if searches.try_start_search(reader.catalog_id, &topic).await? {
        marketing.brands.add_ad_search(reader.workspace_id).await?;
        tokio::spawn(run_search(state.clone(), reader.catalog_id, topic));
    }
    Ok(())
}

pub async fn start_search(state: &Arc<AppState>, member: &WorkspaceMember) {
    let Ok(reader) = member.build_reader() else {
        return;
    };
    if let Err(error) = try_start(state, reader).await {
        tracing::warn!(workspace_id = %reader.workspace_id, %error, "The search did not start.");
    }
}

#[utoipa::path(get, path = "/api/v1/brand/search", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = Option<SearchView>,
        description = "The search for the brand, or null when kilat knows no product or country")))]
pub async fn find_brand_search(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Option<SearchView>>> {
    let marketing = &state.marketing;
    let profile = marketing.brands.find_brand(reader.0.workspace_id).await?;
    let Some(topic) = SearchTopic::build(&profile) else {
        return Ok(Json(None));
    };
    let searches = &marketing.brand_state.searches;
    let found = searches.find_search(reader.catalog_id(), &topic).await?;
    let is_running = found.is_some_and(|search| search.is_running(Utc::now()));
    Ok(Json(find_country(&topic.country).map(|country| {
        SearchView {
            product_type: topic.product_type,
            country,
            is_running,
        }
    })))
}
