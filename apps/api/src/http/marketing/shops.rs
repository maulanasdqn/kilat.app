use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::{Duration, Utc};
use kilat_core::domain::marketing::Product;
use kilat_core::domain::product_type::TypeMatcher;
use kilat_core::domain::shop::{Shop, ShopReader, ShopSnapshot};
use kilat_core::domain::shop_list::{
    ShopFilter, ShopProductFilter, ShopProductSort, ShopSort, ShopSummary,
};
use serde::Deserialize;
use uuid::Uuid;

use super::{build_missing_error, find_trimmed_text, PageQuery};
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::pagination::{PaginatedResponse, PaginationMeta};
use crate::http::AppState;

const MAX_NICHES: usize = 6;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ShopQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub q: Option<String>,
    pub country: Option<String>,
    pub sort: Option<ShopSort>,
    pub niche: Option<String>,
    pub opened_within_days: Option<i64>,
    pub tracked: Option<bool>,
    pub for_brand: Option<bool>,
    pub sells: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ShopProductQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub q: Option<String>,
    pub sort: Option<ShopProductSort>,
}

fn build_page_query(page: Option<i64>, per_page: Option<i64>, q: Option<&String>) -> PageQuery {
    PageQuery {
        page,
        per_page,
        source: None,
        q: q.cloned(),
    }
}

pub async fn find_owned_shop(state: &AppState, tenant_id: Uuid, id: Uuid) -> ApiResult<Shop> {
    let shop = state.marketing.shops.find_shop(tenant_id, id).await?;
    shop.ok_or_else(|| build_missing_error("shop", id).into())
}

fn build_shop_filter(query: &ShopQuery) -> ShopFilter {
    ShopFilter {
        list: build_page_query(query.page, query.per_page, query.q.as_ref()).to_filter(),
        country: find_trimmed_text(query.country.as_ref()).map(|code| code.to_ascii_uppercase()),
        sort: query.sort.unwrap_or_default(),
        niche: find_trimmed_text(query.niche.as_ref()),
        opened_after: query
            .opened_within_days
            .map(|days| Utc::now() - Duration::days(days.max(0))),
        is_tracked_only: query.tracked.unwrap_or_default(),
        fit: find_trimmed_text(query.sells.as_ref()).map(|name| TypeMatcher::build(&[name])),
    }
}

pub(super) async fn load_shop_filter(
    state: &AppState,
    reader: ShopReader,
    query: &ShopQuery,
) -> ApiResult<ShopFilter> {
    let mut filter = build_shop_filter(query);
    if query.for_brand.unwrap_or_default() && filter.fit.is_none() {
        let brands = &state.marketing.brands;
        let profile = brands.find_brand(reader.workspace_id).await?;
        let matcher = TypeMatcher::build(&profile.details.product_types);
        filter.fit = Some(matcher).filter(|matcher| !matcher.is_empty());
    }
    Ok(filter)
}

#[utoipa::path(get, path = "/api/v1/shops", tag = "Marketing",
    security(("api_key" = [])), params(ShopQuery),
    responses((status = 200, body = crate::http::openapi::PaginatedShops)))]
pub async fn list_shops(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ShopQuery>,
) -> ApiResult<Json<PaginatedResponse<ShopSummary>>> {
    let filter = load_shop_filter(&state, reader.0, &query).await?;
    let page = state.marketing.shops.list_shops(reader.0, &filter).await?;
    let list = &filter.list;
    let pagination = PaginationMeta::new(list.page, list.per_page, page.total);
    Ok(Json(PaginatedResponse::new(page.items, pagination)))
}

#[utoipa::path(get, path = "/api/v1/niches", tag = "Marketing", security(("api_key" = [])),
    responses((status = 200, body = Vec<String>, description = "Niches that have ads, the most common first")))]
pub async fn list_niches(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<String>>> {
    let shops = &state.marketing.shops;
    let niches = shops.list_niches(reader.catalog_id(), MAX_NICHES).await?;
    Ok(Json(niches))
}

#[utoipa::path(get, path = "/api/v1/shops/{id}", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = ShopSummary), (status = 404, description = "Not found")))]
pub async fn get_shop(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ShopSummary>> {
    let summary = state
        .marketing
        .shops
        .find_shop_summary(reader.0, id)
        .await?;
    summary
        .map(Json)
        .ok_or_else(|| build_missing_error("shop", id).into())
}

#[utoipa::path(get, path = "/api/v1/shops/{id}/history", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = Vec<ShopSnapshot>), (status = 404, description = "Not found")))]
pub async fn list_shop_history(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<ShopSnapshot>>> {
    find_owned_shop(&state, reader.catalog_id(), id).await?;
    let snapshots = state
        .marketing
        .shops
        .list_shop_snapshots(reader.catalog_id(), id)
        .await?;
    Ok(Json(snapshots))
}

#[utoipa::path(get, path = "/api/v1/shops/{id}/products", tag = "Marketing",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Shop ID"), ShopProductQuery),
    responses((status = 200, body = crate::http::openapi::PaginatedProducts),
              (status = 404, description = "Not found")))]
pub async fn list_shop_products(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Query(query): Query<ShopProductQuery>,
) -> ApiResult<Json<PaginatedResponse<Product>>> {
    let shop = find_owned_shop(&state, reader.catalog_id(), id).await?;
    let filter = ShopProductFilter {
        list: build_page_query(query.page, query.per_page, query.q.as_ref()).to_filter(),
        sort: query.sort.unwrap_or_default(),
    };
    let page = state
        .marketing
        .shops
        .list_shop_products(&shop, &filter)
        .await?;
    let list = &filter.list;
    let pagination = PaginationMeta::new(list.page, list.per_page, page.total);
    Ok(Json(PaginatedResponse::new(page.items, pagination)))
}
