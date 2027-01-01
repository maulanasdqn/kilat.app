use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{Duration, Utc};
use kilat_core::domain::country::{find_late_currency, list_closed_sources};
use kilat_core::domain::marketing::{Product, ProductDraft, ProductSnapshot};
use kilat_core::domain::product_fit::ProductFit;
use kilat_core::domain::product_list::{ProductFilter, ProductSort};
use kilat_core::domain::product_type::TypeMatcher;
use kilat_core::domain::shop::ShopReader;
use kilat_sources::csv_import::parse_products;
use kilat_sources::draft_check::validate_products;
use serde::Deserialize;
use uuid::Uuid;

use super::search::other_rows::find_other_products;
use super::{build_missing_error, find_trimmed_text, read_countries, PageQuery};
use crate::http::access::CatalogReader;
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::pagination::{build_page_reply, PageCount};
use crate::http::AppState;
use paginator_axum::PaginatedJson;

#[utoipa::path(post, path = "/api/v1/products", tag = "Marketing",
    security(("api_key" = [])), request_body = Vec<ProductDraft>,
    responses((status = 201, body = Vec<Product>), (status = 400, description = "Invalid row")))]
pub async fn import_products(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    ValidJson(drafts): ValidJson<Vec<ProductDraft>>,
) -> ApiResult<(StatusCode, Json<Vec<Product>>)> {
    validate_products(&drafts)?;
    save_all(&state, tenant.0.id, &drafts).await
}

#[utoipa::path(post, path = "/api/v1/products/csv", tag = "Marketing",
    security(("api_key" = [])), request_body(content = String, content_type = "text/csv"),
    responses((status = 201, body = Vec<Product>), (status = 400, description = "Invalid row")))]
pub async fn import_product_csv(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    csv_text: String,
) -> ApiResult<(StatusCode, Json<Vec<Product>>)> {
    let drafts = parse_products(&csv_text)?;
    save_all(&state, tenant.0.id, &drafts).await
}

async fn save_all(
    state: &AppState,
    tenant_id: Uuid,
    drafts: &[ProductDraft],
) -> ApiResult<(StatusCode, Json<Vec<Product>>)> {
    let mut products = Vec::with_capacity(drafts.len());
    for draft in drafts {
        let repository = &state.marketing.repository;
        products.push(repository.save_product(tenant_id, draft).await?);
    }
    Ok((StatusCode::CREATED, Json(products)))
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ProductQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub source: Option<String>,
    pub q: Option<String>,
    pub sort: Option<ProductSort>,
    pub launched_within_days: Option<i64>,
    pub currency: Option<String>,
    pub country: Option<String>,
    pub for_brand: Option<bool>,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct CurrencyQuery {
    pub source: Option<String>,
    pub country: Option<String>,
}

impl ProductQuery {
    fn to_filter(&self) -> ApiResult<ProductFilter> {
        let page = PageQuery {
            page: self.page,
            per_page: self.per_page,
            source: self.source.clone(),
            q: self.q.clone(),
        };
        let list = page.to_filter();
        let countries = read_countries(self.country.as_ref())?;
        let hidden = list_closed_sources(&countries, list.source.as_deref());
        Ok(ProductFilter {
            sort: ProductSort::select_for(self.sort, list.source.as_deref(), &hidden),
            list,
            launched_after: self
                .launched_within_days
                .map(|days| Utc::now() - Duration::days(days.max(0))),
            currency: find_trimmed_text(self.currency.as_ref()).map(|code| code.to_uppercase()),
            hidden_sources: hidden,
            late_currency: find_late_currency(&countries),
            hidden_shop: None,
            niche_shops: Vec::new(),
            fit: None,
        })
    }
}

pub(super) async fn load_product_filter(
    state: &AppState,
    reader: ShopReader,
    query: &ProductQuery,
) -> ApiResult<ProductFilter> {
    let mut filter = query.to_filter()?;
    if !query.for_brand.unwrap_or_default() {
        return Ok(filter);
    }
    let marketing = &state.marketing;
    let (profile, mut shop_ids, names) = tokio::try_join!(
        marketing.brands.find_brand(reader.workspace_id),
        marketing.shops.list_tracked_ids(reader.workspace_id),
        marketing.brands.list_followed_names(reader.workspace_id),
    )?;
    let known = marketing.shops.list_named_shops(reader.catalog_id, &names);
    shop_ids.extend(known.await?.into_iter().map(|shop| shop.id));
    let matcher = TypeMatcher::build(&profile.details.product_types);
    let fit = ProductFit { shop_ids, matcher };
    filter.fit = Some(fit).filter(|fit| !fit.is_empty());
    Ok(filter)
}

#[utoipa::path(get, path = "/api/v1/products", tag = "Marketing",
    security(("api_key" = [])), params(ProductQuery),
    responses((status = 200, body = crate::http::openapi::PaginatedProducts)))]
pub async fn list_products(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ProductQuery>,
) -> ApiResult<PaginatedJson<Product>> {
    let filter = load_product_filter(&state, reader.0, &query).await?;
    let page = find_other_products(&state, reader.0, &filter).await?;
    let list = &filter.list;
    let count = PageCount {
        page: list.page,
        per_page: list.per_page,
        total: page.total,
    };
    Ok(build_page_reply(page.items, count))
}

#[utoipa::path(get, path = "/api/v1/products/currencies", tag = "Marketing",
    security(("api_key" = [])), params(CurrencyQuery),
    responses((status = 200, body = Vec<String>, description = "Currencies, the most common first")))]
pub async fn list_currencies(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<CurrencyQuery>,
) -> ApiResult<Json<Vec<String>>> {
    let list = PageQuery::build_source(query.source).to_filter();
    let countries = read_countries(query.country.as_ref())?;
    let filter = ProductFilter {
        hidden_sources: list_closed_sources(&countries, list.source.as_deref()),
        ..ProductFilter::build_default(list)
    };
    let repository = &state.marketing.repository;
    let mut codes = repository
        .list_currencies(reader.catalog_id(), &filter)
        .await?;
    let late = find_late_currency(&countries);
    codes.sort_by_key(|code| late.as_ref() == Some(code));
    Ok(Json(codes))
}

#[utoipa::path(get, path = "/api/v1/products/{id}/history", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Product ID")),
    responses((status = 200, body = Vec<ProductSnapshot>), (status = 404, description = "Not found")))]
pub async fn list_history(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<ProductSnapshot>>> {
    let repository = &state.marketing.repository;
    let snapshots = repository.list_snapshots(reader.catalog_id(), id).await?;
    if snapshots.is_empty() {
        return Err(build_missing_error("product", id).into());
    }
    Ok(Json(snapshots))
}
