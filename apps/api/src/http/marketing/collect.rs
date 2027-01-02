use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::source_search::{
    SearchState, SourceSearch, DAILY_PRIORITY, PERSON_PRIORITY, SEARCH_TRIES,
};
use kilat_sources::collect::CollectRequest;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::source_start::{is_source_open, start_source, SearchStart};
use crate::add_body_rules;
use crate::http::auth::AuthenticatedTenant;
use crate::http::body_rules::build_line_rule;
use crate::http::body_rules::build_name_rule;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const SOURCE_CLOSED: &str = "This source is off. Look at CLOSED_SOURCES.";

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CollectBody {
    #[serde(flatten)]
    pub request: CollectRequest,
    #[serde(default)]
    pub is_daily: bool,
}

add_body_rules! {
    CollectBody => object().field("source", build_name_rule()).field("query", build_line_rule()).optional_field("country", build_name_rule()).optional_field("is_daily", boolean());
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CollectView {
    pub source: String,
    pub query: String,
    pub country: String,
    pub state: SearchState,
    pub row_count: i64,
    pub started_at: DateTime<Utc>,
    pub next_try_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AgainView {
    pub started: usize,
}

impl From<SourceSearch> for CollectView {
    fn from(search: SourceSearch) -> Self {
        Self {
            source: search.topic.source,
            query: search.topic.word,
            country: search.topic.country,
            state: search.state,
            row_count: search.row_count,
            started_at: search.started_at,
            next_try_at: search.next_try_at,
        }
    }
}

async fn load_view(
    state: &AppState,
    catalog_id: Uuid,
    request: &CollectRequest,
) -> ApiResult<Json<CollectView>> {
    let searches = &state.marketing.brand_state.searches;
    let topic = request.build_topic();
    let found = searches.find_search(catalog_id, &topic).await?;
    let missing = || DomainError::NotFound(format!("kilat did not look for \"{}\"", topic.word));
    Ok(Json(found.ok_or_else(missing)?.into()))
}

#[utoipa::path(post, path = "/api/v1/collect", tag = "Marketing",
    security(("api_key" = [])), request_body = CollectBody,
    responses((status = 202, body = CollectView,
                  description = "The search runs. The worker saves the rows, with or without a reader"),
              (status = 400, description = "Invalid query")))]
pub async fn create_collection(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<CollectBody>,
) -> ApiResult<(StatusCode, Json<CollectView>)> {
    state.scrape_service.validate_request(&tenant.0).await?;
    let start = SearchStart {
        priority: if body.is_daily {
            DAILY_PRIORITY
        } else {
            PERSON_PRIORITY
        },
        tries: SEARCH_TRIES,
    };
    if !is_source_open(&state, body.request.source.get_name()) {
        return Err(DomainError::InvalidInput(SOURCE_CLOSED.to_string()).into());
    }
    start_source(&state, tenant.0.id, (&body.request, start)).await?;
    let view = load_view(&state, tenant.0.id, &body.request).await?;
    Ok((StatusCode::ACCEPTED, view))
}

#[utoipa::path(get, path = "/api/v1/collect", tag = "Marketing", security(("api_key" = [])),
    params(("source" = String, Query, description = "The source"),
           ("query" = String, Query, description = "The word or the domain"),
           ("country" = Option<String>, Query, description = "The country of the ads")),
    responses((status = 200, body = CollectView), (status = 404, description = "Not found")))]
pub async fn find_collection(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(request): Query<CollectRequest>,
) -> ApiResult<Json<CollectView>> {
    load_view(&state, tenant.0.id, &request).await
}

#[utoipa::path(post, path = "/api/v1/collect/failed", tag = "Marketing", security(("api_key" = [])),
    responses((status = 200, body = AgainView,
        description = "Starts the searches of people that failed, one more time")))]
pub async fn retry_failed(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<AgainView>> {
    let start = SearchStart {
        priority: DAILY_PRIORITY,
        tries: SEARCH_TRIES,
    };
    let searches = &state.marketing.brand_state.searches;
    let mut started = 0;
    for search in searches.list_failed(tenant.0.id).await? {
        let request = CollectRequest::build_from_topic(&search.topic)?;
        started += usize::from(start_source(&state, tenant.0.id, (&request, start)).await?);
    }
    Ok(Json(AgainView { started }))
}
