use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::shop_figures::ShopFigures;
use uuid::Uuid;

use super::find_owned_shop;
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[utoipa::path(get, path = "/api/v1/shops/{id}/figures", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = ShopFigures), (status = 404, description = "Not found")))]
pub async fn get_shop_figures(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ShopFigures>> {
    let shop = find_owned_shop(&state, reader.catalog_id(), id).await?;
    let figures = state.marketing.shops.load_shop_figures(&shop).await?;
    Ok(Json(figures))
}
