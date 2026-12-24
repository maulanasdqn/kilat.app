use std::slice;
use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::country::{find_country, Country};
use kilat_core::domain::daily_search::WatchedBrand;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::source_search::{SearchTopic, PERSON_PRIORITY};
use serde::Serialize;

use super::brand_daily::start_topics;
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::AppState;

const MAX_SEARCHES: i64 = 30;

#[derive(Serialize, utoipa::ToSchema)]
pub struct SearchView {
    pub product_type: String,
    pub country: Country,
    pub is_running: bool,
}

async fn try_start(state: &AppState, reader: ShopReader) -> Result<(), DomainError> {
    let brands = &state.marketing.brands;
    let profile = brands.find_brand(reader.workspace_id).await?;
    let mut searches = profile.ad_searches;
    for topic in WatchedBrand::build(&profile, Vec::new()).list_product_topics() {
        if searches >= MAX_SEARCHES {
            return Ok(());
        }
        let start = (slice::from_ref(&topic), PERSON_PRIORITY);
        if start_topics(state, reader.catalog_id, start).await? > 0 {
            brands.add_ad_search(reader.workspace_id).await?;
            searches += 1;
        }
    }
    Ok(())
}

pub async fn start_search(state: &AppState, member: &WorkspaceMember) {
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
    let Some(topic) = SearchTopic::build_for_brand(&profile) else {
        return Ok(Json(None));
    };
    let searches = &marketing.brand_state.searches;
    let found = searches.find_search(reader.catalog_id(), &topic).await?;
    let is_running = found.is_some_and(|search| search.is_running(Utc::now()));
    let product_type = profile.details.product_types.first().cloned();
    let country = find_country(&topic.country);
    Ok(Json(product_type.zip(country).map(
        |(product_type, country)| SearchView {
            product_type,
            country,
            is_running,
        },
    )))
}
