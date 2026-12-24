use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::shop::{Shop, ShopTracking};
use uuid::Uuid;

use super::shops::find_owned_shop;
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::AppState;

async fn save_tracking(
    state: &AppState,
    shop: &Shop,
    tracking: ShopTracking,
) -> ApiResult<Json<Shop>> {
    let saved = state
        .marketing
        .shops
        .save_shop_tracking(shop, tracking)
        .await?;
    Ok(Json(saved))
}

#[utoipa::path(put, path = "/api/v1/shops/{id}/tracked", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = Shop), (status = 404, description = "Not found")))]
pub async fn save_shop_tracked(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Shop>> {
    let shop = find_owned_shop(&state, tenant.0.id, id).await?;
    save_tracking(&state, &shop, ShopTracking::Tracked).await
}

#[utoipa::path(delete, path = "/api/v1/shops/{id}/tracked", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = Shop), (status = 404, description = "Not found")))]
pub async fn delete_shop_tracked(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Shop>> {
    let shop = find_owned_shop(&state, tenant.0.id, id).await?;
    save_tracking(&state, &shop, ShopTracking::Untracked).await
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
