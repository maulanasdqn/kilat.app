use std::slice;
use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::country::{find_country, Country};
use kilat_core::domain::daily_search::WatchedBrand;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::source_search::PERSON_PRIORITY;
use serde::Serialize;
use uuid::Uuid;

use super::brand_daily::start_topics;
use super::questions::looks::start_first_looks;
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

async fn try_start_questions(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let marketing = &state.marketing;
    if marketing.questions.find_service().is_err() {
        return Ok(());
    }
    let brand = marketing.brands.find_watched(workspace_id).await?;
    start_first_looks(state, workspace_id, &brand.list_question_topics()).await
}

pub async fn start_search(state: &AppState, member: &WorkspaceMember) {
    let Ok(reader) = member.build_reader() else {
        return;
    };
    if let Err(error) = try_start(state, reader).await {
        tracing::warn!(workspace_id = %reader.workspace_id, %error, "The search did not start.");
    }
    if let Err(error) = try_start_questions(state, reader.workspace_id).await {
        tracing::warn!(workspace_id = %reader.workspace_id, %error, "The look for questions did not start.");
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
    let topics = WatchedBrand::build(&profile, Vec::new()).list_first_topics();
    let searches = &marketing.brand_state.searches;
    let found = searches.list_searches(reader.catalog_id(), &topics).await?;
    let is_running = found.iter().any(|search| search.is_running(Utc::now()));
    let product_type = profile.details.product_types.first().cloned();
    let country = profile.countries.first();
    let country = country.and_then(|code| find_country(code));
    Ok(Json(product_type.zip(country).map(
        |(product_type, country)| SearchView {
            product_type,
            country,
            is_running,
        },
    )))
}
