use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::tiktok_profile::{find_tiktok_handle, TikTokFigures};
use uuid::Uuid;

use super::find_owned_shop;
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[utoipa::path(get, path = "/api/v1/shops/{id}/tiktok", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = TikTokFigures,
                  description = "The TikTok account of the shop, with the newest videos and the follower history"),
              (status = 404, description = "Not found")))]
pub async fn get_shop_tiktok(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<TikTokFigures>> {
    let shop = find_owned_shop(&state, reader.catalog_id(), id).await?;
    let stack = shop.details.stack.as_ref();
    let Some(handle) = stack.and_then(|stack| find_tiktok_handle(&stack.socials)) else {
        return Ok(Json(TikTokFigures::default()));
    };
    let figures = state.marketing.shops.load_tiktok_figures(&handle).await?;
    Ok(Json(figures))
}
