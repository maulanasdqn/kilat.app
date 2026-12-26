use crate::http::valid_json::ValidJson;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::daily_search::find_awake_start;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::shop::{Shop, ShopReader, ShopTracking};
use kilat_core::domain::source_search::{SearchState, PERSON_PRIORITY, SHOP_TRIES};
use kilat_sources::collect::{validate_shop_domain, CollectRequest, CollectSource};
use serde::Deserialize;
use uuid::Uuid;

use super::brand_daily::start_follow;
use super::brand_follows::validate_follow_room;
use super::follow_wishes::{save_wish, FollowWish};
use super::shops::find_owned_shop;
use super::source_start::{start_source, wait_for_source, SearchStart};
use crate::add_request_schema;
use crate::http::access::WorkspaceMember;
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const SHOP_TIMEOUT: Duration = Duration::from_secs(90);
const UNREAD_SHOP: &str = "We could not read this shop. Check the address, or try another shop.";

#[derive(Deserialize, utoipa::ToSchema, utoipa::IntoParams, ZodSchema)]
pub struct TrackShopRequest {
    #[zod(max_length(16384))]
    pub domain: String,
}

add_request_schema!(TrackShopRequest);

pub(super) fn build_shop_request(domain: String) -> CollectRequest {
    CollectRequest {
        source: CollectSource::Shopify,
        query: domain,
        country: None,
        is_name: false,
        is_full: false,
    }
}

pub(super) async fn fetch_shop(
    state: &AppState,
    catalog_id: Uuid,
    domain: String,
) -> ApiResult<Shop> {
    let request = build_shop_request(domain);
    let start = SearchStart {
        priority: PERSON_PRIORITY,
        tries: SHOP_TRIES,
    };
    start_source(state, catalog_id, (&request, start)).await?;
    let topic = request.build_topic();
    let found = wait_for_source(state, catalog_id, (&topic, SHOP_TIMEOUT)).await?;
    let shops = &state.marketing.shops;
    let shop = match found.and_then(|search| search.shop_id) {
        Some(id) => shops.find_shop(catalog_id, id).await?,
        None => None,
    };
    shop.ok_or_else(|| DomainError::InvalidInput(UNREAD_SHOP.to_string()).into())
}

pub(super) async fn save_tracked_shop(
    state: &AppState,
    reader: ShopReader,
    shop: &Shop,
) -> ApiResult<Shop> {
    let shops = &state.marketing.shops;
    let tracked = ShopTracking::Tracked;
    let saved = shops.save_shop_tracking(shop, reader.workspace_id, tracked);
    let saved = saved.await?;
    start_follow(state, reader, &saved.details.name).await;
    Ok(saved)
}

#[utoipa::path(post, path = "/api/v1/shops/tracked", tag = "Marketing",
    security(("api_key" = [])), request_body = TrackShopRequest,
    responses((status = 200, body = Shop), (status = 400, description = "No shop at this address"),
              (status = 202, body = FollowWish, description = "kilat does not know this shop. It reads the shop, and then follows it"),
              (status = 402, description = "The workspace follows the highest number of shops")))]
pub async fn create_shop_tracked(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<TrackShopRequest>,
) -> ApiResult<Response> {
    let reader = member.build_reader()?;
    let domain = validate_shop_domain(&body.domain)?;
    let domain = domain.trim_start_matches("www.").to_string();
    validate_follow_room(&state, reader).await?;
    let shops = &state.marketing.shops;
    let found = shops.find_shop_domain(reader.catalog_id, &domain).await?;
    let Some(shop) = found else {
        return save_wish(&state, &member, domain).await;
    };
    let saved = save_tracked_shop(&state, reader, &shop).await?;
    Ok(Json(saved).into_response())
}

#[utoipa::path(put, path = "/api/v1/shops/{id}/tracked", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = Shop), (status = 404, description = "Not found")))]
pub async fn save_shop_tracked(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Shop>> {
    let reader = member.build_reader()?;
    let shop = find_owned_shop(&state, reader.catalog_id, id).await?;
    validate_follow_room(&state, reader).await?;
    let saved = save_tracked_shop(&state, reader, &shop).await?;
    Ok(Json(saved))
}

#[utoipa::path(delete, path = "/api/v1/shops/{id}/tracked", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = Shop), (status = 404, description = "Not found")))]
pub async fn delete_shop_tracked(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Shop>> {
    let reader = member.build_reader()?;
    let shop = find_owned_shop(&state, reader.catalog_id, id).await?;
    let shops = &state.marketing.shops;
    let untracked = ShopTracking::Untracked;
    let saved = shops.save_shop_tracking(&shop, reader.workspace_id, untracked);
    let brands = &state.marketing.brands;
    brands
        .delete_followed_name(reader.workspace_id, &shop.details.name)
        .await?;
    Ok(Json(saved.await?))
}

async fn list_lost_wishes(state: &AppState, catalog_id: Uuid) -> ApiResult<Vec<String>> {
    let brands = &state.marketing.brands;
    let wishes = brands.list_all_wishes(find_awake_start(Utc::now()));
    let wishes = wishes.await?.into_iter();
    let topics: Vec<_> = wishes
        .map(|domain| build_shop_request(domain).build_topic())
        .collect();
    let searches = &state.marketing.brand_state.searches;
    let mut found = searches.list_searches(catalog_id, &topics).await?;
    found.retain(|search| search.state == SearchState::Failed);
    Ok(found.into_iter().map(|search| search.topic.word).collect())
}

#[utoipa::path(get, path = "/api/v1/shops/tracked/domains", tag = "Marketing",
    security(("api_key" = [])),
    responses((status = 200, body = String, content_type = "text/plain",
               description = "One tracked shop domain on each line")))]
pub async fn list_tracked_domains(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
) -> ApiResult<String> {
    let marketing = &state.marketing;
    let watched = marketing.brands.list_watched(find_awake_start(Utc::now()));
    let watched = watched.await?.into_iter();
    let names: Vec<String> = watched.flat_map(|brand| brand.follows).collect();
    let (mut domains, known) = tokio::try_join!(
        marketing.shops.list_tracked_domains(tenant.0.id),
        marketing.shops.list_named_shops(tenant.0.id, &names),
    )?;
    domains.extend(known.into_iter().map(|shop| shop.details.domain));
    domains.extend(list_lost_wishes(&state, tenant.0.id).await?);
    domains.sort_unstable();
    domains.dedup();
    Ok(domains.join("\n"))
}
