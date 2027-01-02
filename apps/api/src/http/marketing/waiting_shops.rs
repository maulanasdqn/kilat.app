use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::brand_site::build_domain_name;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::source_search::{SearchState, PERSON_PRIORITY};
use serde::Serialize;

use super::follow_wishes::{save_followed_shop, start_new_shop};
use super::shop_tracking::{build_shop_request, TrackShopRequest};
use super::source_start::is_source_open;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WaitingState {
    Email,
    Reading,
    Slow,
    Failed,
    NoAnswer,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct WaitingShop {
    pub domain: String,
    pub name: String,
    pub state: WaitingState,
}

async fn find_read_state(
    state: &Arc<AppState>,
    reader: ShopReader,
    domain: &str,
) -> ApiResult<WaitingState> {
    let topic = build_shop_request(domain.to_string()).build_topic();
    if !is_source_open(state, &topic.source) {
        return Ok(WaitingState::Slow);
    }
    let searches = &state.marketing.brand_state.searches;
    let found = searches.find_search(reader.catalog_id, &topic).await?;
    let now = Utc::now();
    let Some(search) = found.filter(|search| !search.is_open(now, PERSON_PRIORITY)) else {
        start_new_shop(state, reader, domain.to_string());
        return Ok(WaitingState::Reading);
    };
    Ok(match search.state {
        SearchState::Waiting => WaitingState::Slow,
        SearchState::Running if search.is_new_try() => WaitingState::Slow,
        SearchState::Running => WaitingState::Reading,
        SearchState::Failed => WaitingState::NoAnswer,
        SearchState::Found | SearchState::Empty | SearchState::Closed => WaitingState::Failed,
    })
}

async fn load_waiting_shop(
    state: &Arc<AppState>,
    member: &WorkspaceMember,
    domain: String,
) -> ApiResult<Option<WaitingShop>> {
    let reader = member.build_reader()?;
    let shops = &state.marketing.shops;
    if !member.is_confirmed {
        return Ok(Some(build_waiting(domain, WaitingState::Email)));
    }
    if let Some(shop) = shops.find_shop_domain(reader.catalog_id, &domain).await? {
        save_followed_shop(state, reader, (&shop, &domain)).await?;
        return Ok(None);
    }
    let found = find_read_state(state, reader, &domain).await?;
    Ok(Some(build_waiting(domain, found)))
}

fn build_waiting(domain: String, state: WaitingState) -> WaitingShop {
    WaitingShop {
        name: build_domain_name(&domain),
        domain,
        state,
    }
}

#[utoipa::path(get, path = "/api/v1/shops/waiting", tag = "Marketing",
    security(("api_key" = [])),
    responses((status = 200, body = Vec<WaitingShop>, description = "The new addresses that kilat does not follow yet")))]
pub async fn list_waiting_shops(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<WaitingShop>>> {
    let brands = &state.marketing.brands;
    let mut rows = Vec::new();
    for domain in brands.list_wishes(member.workspace_id).await? {
        rows.extend(load_waiting_shop(&state, &member, domain).await?);
    }
    Ok(Json(rows))
}

#[utoipa::path(delete, path = "/api/v1/shops/waiting", tag = "Marketing",
    security(("api_key" = [])), params(TrackShopRequest),
    responses((status = 204, description = "kilat does not wait for this address")))]
pub async fn delete_waiting_shop(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<TrackShopRequest>,
) -> ApiResult<StatusCode> {
    let brands = &state.marketing.brands;
    brands
        .delete_wish(member.workspace_id, &query.domain)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
