use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::shop::{Shop, ShopReader, ShopTracking};
use kilat_sources::collect::{validate_shop_domain, CollectRequest, CollectSource};
use serde::Deserialize;
use uuid::Uuid;

use super::collect::collect_rows;
use super::shops::find_owned_shop;
use crate::http::access::WorkspaceMember;
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::AppState;

const MAX_TRACKED_SHOPS: i64 = 20;
const NO_SHOP: &str = "We could not read this shop. Check the address, or try another shop.";

#[derive(Deserialize, utoipa::ToSchema)]
pub struct TrackShopRequest {
    pub domain: String,
}

async fn validate_shop_room(state: &AppState, reader: ShopReader) -> ApiResult<()> {
    if reader.workspace_id == reader.catalog_id {
        return Ok(());
    }
    let shops = &state.marketing.shops;
    if shops.count_tracked_shops(reader.workspace_id).await? < MAX_TRACKED_SHOPS {
        return Ok(());
    }
    let message = format!("You follow {MAX_TRACKED_SHOPS} shops. Unfollow one first.");
    Err(DomainError::QuotaExceeded(message).into())
}

async fn collect_shop(state: &AppState, catalog_id: Uuid, domain: String) -> ApiResult<Shop> {
    let found = state.tenant_repo.find_by_id(catalog_id).await?;
    let tenant = found.ok_or_else(|| DomainError::NotFound(format!("tenant {catalog_id}")))?;
    let request = CollectRequest {
        source: CollectSource::Shopify,
        query: domain,
        country: None,
    };
    let collected = collect_rows(state, &tenant, &request).await?;
    let shop = collected.ok().and_then(|rows| rows.shop);
    shop.ok_or_else(|| DomainError::InvalidInput(NO_SHOP.to_string()).into())
}

async fn track_shop(state: &AppState, reader: ShopReader, shop: &Shop) -> ApiResult<Json<Shop>> {
    let shops = &state.marketing.shops;
    let tracked = ShopTracking::Tracked;
    let saved = shops.save_shop_tracking(shop, reader.workspace_id, tracked);
    Ok(Json(saved.await?))
}

#[utoipa::path(post, path = "/api/v1/shops/tracked", tag = "Marketing",
    security(("api_key" = [])), request_body = TrackShopRequest,
    responses((status = 200, body = Shop), (status = 400, description = "No shop at this address"),
              (status = 402, description = "The workspace follows the highest number of shops"),
              (status = 403, description = "The email is not confirmed")))]
pub async fn create_shop_tracked(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Json(body): Json<TrackShopRequest>,
) -> ApiResult<Json<Shop>> {
    member.validate_confirmed()?;
    let reader = member.build_reader()?;
    let domain = validate_shop_domain(&body.domain)?;
    validate_shop_room(&state, reader).await?;
    let shops = &state.marketing.shops;
    let shop = match shops.find_shop_domain(reader.catalog_id, &domain).await? {
        Some(shop) => shop,
        None => collect_shop(&state, reader.catalog_id, domain).await?,
    };
    track_shop(&state, reader, &shop).await
}

#[utoipa::path(put, path = "/api/v1/shops/{id}/tracked", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = Shop), (status = 404, description = "Not found")))]
pub async fn save_shop_tracked(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Shop>> {
    member.validate_confirmed()?;
    let reader = member.build_reader()?;
    let shop = find_owned_shop(&state, reader.catalog_id, id).await?;
    validate_shop_room(&state, reader).await?;
    track_shop(&state, reader, &shop).await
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
    Ok(Json(saved.await?))
}

#[utoipa::path(get, path = "/api/v1/shops/tracked/domains", tag = "Marketing",
    security(("api_key" = [])),
    responses((status = 200, body = String, content_type = "text/plain",
               description = "One tracked shop domain on each line")))]
pub async fn list_tracked_domains(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
) -> ApiResult<String> {
    let domains = state
        .marketing
        .shops
        .list_tracked_domains(tenant.0.id)
        .await?;
    Ok(domains.join("\n"))
}
