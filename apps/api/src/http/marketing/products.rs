use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{Duration, Utc};
use kilat_core::domain::marketing::{Product, ProductDraft, ProductSnapshot};
use kilat_core::domain::product_list::{ProductFilter, ProductSort};
use kilat_sources::csv_import::parse_products;
use kilat_sources::draft_check::validate_products;
use serde::Deserialize;
use uuid::Uuid;

use super::{build_missing_error, PageQuery};
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::pagination::{PaginatedResponse, PaginationMeta};
use crate::http::AppState;

#[utoipa::path(post, path = "/api/v1/products", tag = "Marketing",
    security(("api_key" = [])), request_body = Vec<ProductDraft>,
    responses((status = 201, body = Vec<Product>), (status = 400, description = "Invalid row")))]
pub async fn import_products(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Json(drafts): Json<Vec<ProductDraft>>,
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
}

impl ProductQuery {
    pub(super) fn to_filter(&self) -> ProductFilter {
        let page = PageQuery {
            page: self.page,
            per_page: self.per_page,
            source: self.source.clone(),
            q: self.q.clone(),
        };
        ProductFilter {
            list: page.to_filter(),
            sort: self.sort.unwrap_or_default(),
            launched_after: self
                .launched_within_days
                .map(|days| Utc::now() - Duration::days(days.max(0))),
        }
    }
}

#[utoipa::path(get, path = "/api/v1/products", tag = "Marketing",
    security(("api_key" = [])), params(ProductQuery),
    responses((status = 200, body = crate::http::openapi::PaginatedProducts)))]
pub async fn list_products(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<ProductQuery>,
) -> ApiResult<Json<PaginatedResponse<Product>>> {
    let filter = query.to_filter();
    let repository = &state.marketing.repository;
    let page = repository.list_products(tenant.0.id, &filter).await?;
    let list = &filter.list;
    let pagination = PaginationMeta::new(list.page, list.per_page, page.total);
    Ok(Json(PaginatedResponse::new(page.items, pagination)))
}

#[utoipa::path(get, path = "/api/v1/products/{id}/history", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Product ID")),
    responses((status = 200, body = Vec<ProductSnapshot>), (status = 404, description = "Not found")))]
pub async fn list_history(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<ProductSnapshot>>> {
    let repository = &state.marketing.repository;
    let snapshots = repository.list_snapshots(tenant.0.id, id).await?;
    if snapshots.is_empty() {
        return Err(build_missing_error("product", id).into());
    }
    Ok(Json(snapshots))
}
