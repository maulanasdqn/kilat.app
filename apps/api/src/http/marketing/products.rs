use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::marketing::{Product, ProductDraft, ProductSnapshot};
use kilat_sources::csv_import::parse_products;
use kilat_sources::draft_check::validate_products;
use uuid::Uuid;

use super::{build_not_found, PageQuery};
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::pagination::PaginatedResponse;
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

#[utoipa::path(get, path = "/api/v1/products", tag = "Marketing",
    security(("api_key" = [])), params(PageQuery),
    responses((status = 200, body = crate::http::openapi::PaginatedProducts)))]
pub async fn list_products(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<PageQuery>,
) -> ApiResult<Json<PaginatedResponse<Product>>> {
    let filter = query.to_filter();
    let repository = &state.marketing.repository;
    let page = repository.list_products(tenant.0.id, &filter).await?;
    Ok(Json(PaginatedResponse::new(
        page.items,
        filter.page,
        filter.per_page,
        page.total,
    )))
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
        return Err(build_not_found("product", id).into());
    }
    Ok(Json(snapshots))
}
