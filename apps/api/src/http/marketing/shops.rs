use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use kilat_core::domain::brand_index::format_name_key;
use kilat_core::domain::marketing::Product;
use kilat_core::domain::product_type::TypeMatcher;
use kilat_core::domain::shop::{list_domain_forms, Shop, ShopReader, ShopSnapshot};
use kilat_core::domain::shop_list::{
    ShopFilter, ShopProductFilter, ShopProductSort, ShopSort, ShopSummary,
};
use serde::Deserialize;
use uuid::Uuid;

use super::search::other_rows::find_other_shops;
use super::{build_missing_error, find_trimmed_text, PageQuery};
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::pagination::{build_page_reply, PageCount};
use crate::http::AppState;
use paginator_axum::PaginatedJson;

#[path = "shop_figures.rs"]
pub mod figures;
#[path = "shop_tiktok.rs"]
pub mod tiktok;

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
    pub since: Option<i64>,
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

async fn update_followed(
    state: &AppState,
    reader: ShopReader,
    rows: &mut [ShopSummary],
) -> ApiResult<()> {
    let brands = &state.marketing.brands;
    let names = brands.list_followed_names(reader.workspace_id).await?;
    let keys: Vec<String> = names.iter().map(|name| format_name_key(name)).collect();
    for row in rows {
        row.shop.is_tracked |= keys.contains(&format_name_key(&row.shop.details.name));
    }
    Ok(())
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
        hidden_domains: Vec::new(),
        fit: find_trimmed_text(query.sells.as_ref()).map(|name| TypeMatcher::build(&[name])),
    }
}

pub(super) async fn load_shop_filter(
    state: &AppState,
    reader: ShopReader,
    query: &ShopQuery,
) -> ApiResult<ShopFilter> {
    let mut filter = build_shop_filter(query);
    let brands = &state.marketing.brands;
    let profile = brands.find_brand(reader.workspace_id).await?;
    if let Some(website) = profile
        .details
        .website
        .filter(|_| filter.list.search.is_none())
    {
        filter.hidden_domains = list_domain_forms(&website);
    }
    if query.for_brand.unwrap_or_default() && filter.fit.is_none() {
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
) -> ApiResult<PaginatedJson<ShopSummary>> {
    let filter = load_shop_filter(&state, reader.0, &query).await?;
    let mut page = find_other_shops(&state, reader.0, &filter).await?;
    update_followed(&state, reader.0, &mut page.items).await?;
    let list = &filter.list;
    let count = PageCount {
        page: list.page,
        per_page: list.per_page,
        total: page.total,
    };
    Ok(build_page_reply(page.items, count))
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
    let shops = &state.marketing.shops;
    let mut summary = shops.find_shop_summary(reader.0, id).await?;
    update_followed(&state, reader.0, summary.as_mut_slice()).await?;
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
) -> ApiResult<PaginatedJson<Product>> {
    let shop = find_owned_shop(&state, reader.catalog_id(), id).await?;
    let filter = ShopProductFilter {
        list: build_page_query(query.page, query.per_page, query.q.as_ref()).to_filter(),
        sort: query.sort.unwrap_or_default(),
        has_all_colors: query.since.is_some(),
        since: query
            .since
            .and_then(|since| DateTime::from_timestamp(since, 0)),
    };
    let page = state
        .marketing
        .shops
        .list_shop_products(&shop, &filter)
        .await?;
    let list = &filter.list;
    let count = PageCount {
        page: list.page,
        per_page: list.per_page,
        total: page.total,
    };
    Ok(build_page_reply(page.items, count))
}
