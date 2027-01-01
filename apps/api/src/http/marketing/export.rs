use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use kilat_core::domain::list_page::ListFilter;

use super::ad_explorer::AdQuery;
use super::advertisers::AdvertiserQuery;
use super::csv_rows::{
    build_ad_row, build_advertiser_row, build_csv, build_product_row, build_shop_row,
    ADVERTISER_COLUMNS, AD_COLUMNS, PRODUCT_COLUMNS, SHOP_COLUMNS,
};
use super::products::{load_product_filter, ProductQuery};
use super::search::other_rows::add_niche_shops;
use super::shops::{load_shop_filter, ShopQuery};
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::AppState;

const EXPORT_ROWS: i64 = 1000;
const CSV_TYPE: &str = "text/csv; charset=utf-8";

fn build_export_list(list: &ListFilter) -> ListFilter {
    ListFilter {
        page: 1,
        per_page: EXPORT_ROWS,
        ..list.clone()
    }
}

fn build_csv_answer(name: &str, body: String) -> Response {
    let disposition = format!("attachment; filename=\"kilat-{name}.csv\"");
    (
        [
            (CONTENT_TYPE, CSV_TYPE.to_string()),
            (CONTENT_DISPOSITION, disposition),
        ],
        body,
    )
        .into_response()
}

#[utoipa::path(get, path = "/api/v1/shops/export", tag = "Marketing", security(("api_key" = [])),
    params(ShopQuery), responses((status = 200, content_type = "text/csv", body = String,
    description = "Up to 1000 shops as CSV, with the same filters as the shop list")))]
pub async fn export_shops(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ShopQuery>,
) -> ApiResult<Response> {
    let mut filter = load_shop_filter(&state, reader.0, &query).await?;
    filter.list = build_export_list(&filter.list);
    let page = state.marketing.shops.list_shops(reader.0, &filter).await?;
    let body = build_csv(&SHOP_COLUMNS, page.items.iter().map(build_shop_row))?;
    Ok(build_csv_answer("shops", body))
}

#[utoipa::path(get, path = "/api/v1/ads/export", tag = "Marketing", security(("api_key" = [])),
    params(AdQuery), responses((status = 200, content_type = "text/csv", body = String,
    description = "Up to 1000 ads as CSV, with the same filters as the ad list")))]
pub async fn export_ads(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<AdQuery>,
) -> ApiResult<Response> {
    let mut filter = query.load_filter(&state, reader.catalog_id()).await?;
    filter.list = build_export_list(&filter.list);
    let page = state
        .marketing
        .repository
        .list_ads(reader.catalog_id(), &filter)
        .await?;
    let body = build_csv(&AD_COLUMNS, page.items.iter().map(build_ad_row))?;
    Ok(build_csv_answer("ads", body))
}

#[utoipa::path(get, path = "/api/v1/advertisers/export", tag = "Marketing",
    security(("api_key" = [])), params(AdvertiserQuery),
    responses((status = 200, content_type = "text/csv", body = String,
    description = "Up to 1000 advertisers as CSV, with the same filters as the list")))]
pub async fn export_advertisers(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<AdvertiserQuery>,
) -> ApiResult<Response> {
    let mut filter = query.load_filter(&state, reader.0).await?;
    filter.list = build_export_list(&filter.list);
    let page = state
        .marketing
        .repository
        .list_advertisers(reader.catalog_id(), &filter)
        .await?;
    let body = build_csv(
        &ADVERTISER_COLUMNS,
        page.items.iter().map(build_advertiser_row),
    )?;
    Ok(build_csv_answer("advertisers", body))
}

#[utoipa::path(get, path = "/api/v1/products/export", tag = "Marketing",
    security(("api_key" = [])), params(ProductQuery),
    responses((status = 200, content_type = "text/csv", body = String,
    description = "Up to 1000 products as CSV, with the same filters as the list")))]
pub async fn export_products(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ProductQuery>,
) -> ApiResult<Response> {
    let mut filter = load_product_filter(&state, reader.0, &query).await?;
    filter.list = build_export_list(&filter.list);
    let filter = add_niche_shops(&state, reader.0, &filter).await?;
    let page = state
        .marketing
        .repository
        .list_products(reader.catalog_id(), &filter)
        .await?;
    let body = build_csv(&PRODUCT_COLUMNS, page.items.iter().map(build_product_row))?;
    Ok(build_csv_answer("products", body))
}
