use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::ad_list::{AdFilter, AdSort};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::Product;
use kilat_core::domain::product_change::{
    build_product_link, find_old_price, find_recent_sales, ProductDetail,
};
use kilat_core::domain::product_place::find_recent_places;
use uuid::Uuid;

use super::build_missing_error;
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::AppState;

const ONE_AD: ListFilter = ListFilter {
    source: None,
    search: None,
    page: 1,
    per_page: 1,
};

async fn load_ad_numbers(state: &AppState, product: &Product) -> ApiResult<(i64, Option<i64>)> {
    let Some(link) = build_product_link(product) else {
        return Ok((0, None));
    };
    let filter = AdFilter {
        sort: AdSort::Running,
        product: Some(link),
        ..AdFilter::build_default(ONE_AD)
    };
    let repository = &state.marketing.repository;
    let page = repository.list_ads(product.tenant_id, &filter).await?;
    let longest = page.items.first().and_then(|ad| ad.days_running);
    Ok((page.total, longest))
}

async fn count_shop_products(
    state: &AppState,
    reader: CatalogReader,
    product: &Product,
) -> ApiResult<Option<i64>> {
    let Some(shop_id) = product.shop_id else {
        return Ok(None);
    };
    let shops = &state.marketing.shops;
    let shop = shops.find_shop(reader.catalog_id(), shop_id).await?;
    Ok(shop.and_then(|shop| shop.details.product_count))
}

#[utoipa::path(get, path = "/api/v1/products/{id}", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Product ID")),
    responses((status = 200, body = ProductDetail), (status = 404, description = "Not found")))]
pub async fn find_product(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ProductDetail>> {
    let repository = &state.marketing.repository;
    let catalog_id = reader.catalog_id();
    let product = repository
        .find_product(catalog_id, id)
        .await?
        .ok_or_else(|| build_missing_error("product", id))?;
    let snapshots = repository.list_snapshots(catalog_id, id).await?;
    let (ad_count, longest_ad_days) = load_ad_numbers(&state, &product).await?;
    Ok(Json(ProductDetail {
        old_price: find_old_price((product.details.price, product.details.stock), &snapshots),
        recent_sales: find_recent_sales(&snapshots, Utc::now()),
        recent_places: find_recent_places(&snapshots, Utc::now()),
        shop_product_count: count_shop_products(&state, reader, &product).await?,
        ad_count,
        longest_ad_days,
        other_colors: state.marketing.shops.list_other_colors(&product).await?,
        product,
    }))
}
