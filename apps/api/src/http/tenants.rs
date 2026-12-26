use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::auth::AdminAuth;
use super::error::ApiResult;
use super::AppState;
use crate::add_body_rules;
use crate::http::body_rules::build_link_rule;
use crate::http::body_rules::build_name_rule;
use crate::http::body_rules::build_whole_rule;
use kilat_core::domain::entity::{Tenant, TenantPlan};
use kilat_core::domain::validation::{validate_email, validate_webhook_url};
use zod_rs::prelude::*;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ListQuery {
    #[serde(default = "get_default_page")]
    pub page: i64,
    #[serde(default = "get_default_per_page")]
    pub per_page: i64,
}

fn get_default_page() -> i64 {
    1
}
fn get_default_per_page() -> i64 {
    20
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateTenantRequest {
    pub email: String,
    #[serde(default)]
    pub plan: Option<TenantPlan>,
}

add_body_rules! {
    CreateTenantRequest => object().field("email", build_name_rule()).optional_field("plan", build_name_rule());
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct UpdateTenantRequest {
    pub plan: Option<TenantPlan>,
    pub active: Option<bool>,
    pub webhook_url: Option<String>,
    pub rate_limit_rpm: Option<i32>,
    pub concurrent_limit: Option<i32>,
}

add_body_rules! {
    UpdateTenantRequest => object().optional_field("plan", build_name_rule()).optional_field("active", boolean()).optional_field("webhook_url", build_link_rule()).optional_field("rate_limit_rpm", build_whole_rule()).optional_field("concurrent_limit", build_whole_rule());
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ApiKeyResponse {
    pub api_key: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TenantCreatedResponse {
    pub id: Uuid,
    pub email: String,
    pub api_key: String,
    pub plan: TenantPlan,
    pub active: bool,
    pub rate_limit_rpm: i32,
    pub concurrent_limit: i32,
    pub created_at: DateTime<Utc>,
}

impl From<Tenant> for TenantCreatedResponse {
    fn from(t: Tenant) -> Self {
        Self {
            id: t.id,
            email: t.email,
            api_key: t.api_key,
            plan: t.plan,
            active: t.active,
            rate_limit_rpm: t.rate_limit_rpm,
            concurrent_limit: t.concurrent_limit,
            created_at: t.created_at,
        }
    }
}

#[utoipa::path(get, path = "/api/v1/admin/tenants", tag = "Admin",
    security(("api_key" = [])), params(ListQuery),
    responses((status = 200, body = Vec<TenantCreatedResponse>)))]
pub async fn list_tenants(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<TenantCreatedResponse>>> {
    let offset = (q.page - 1) * q.per_page;
    let tenants = state.tenant_repo.list(q.per_page, offset).await?;
    Ok(Json(tenants.into_iter().map(Into::into).collect()))
}

#[utoipa::path(post, path = "/api/v1/admin/tenants", tag = "Admin",
    security(("api_key" = [])), request_body = CreateTenantRequest,
    responses((status = 200, body = TenantCreatedResponse)))]
pub async fn create_tenant(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<CreateTenantRequest>,
) -> ApiResult<Json<TenantCreatedResponse>> {
    validate_email(&body.email)?;
    let plan = body.plan.unwrap_or(TenantPlan::Free);
    let tenant = state.tenant_repo.create(&body.email, plan).await?;
    Ok(Json(tenant.into()))
}

#[utoipa::path(patch, path = "/api/v1/admin/tenants/{id}", tag = "Admin",
    security(("api_key" = [])), request_body = UpdateTenantRequest,
    params(("id" = Uuid, Path, description = "Tenant ID")),
    responses((status = 200, body = Value)))]
pub async fn update_tenant(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<UpdateTenantRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    if let Some(plan) = body.plan {
        state.tenant_repo.update_plan(id, plan).await?;
    }
    if let Some(active) = body.active {
        state.tenant_repo.set_active(id, active).await?;
    }
    if let Some(ref url) = body.webhook_url {
        validate_webhook_url(url)?;
        let url_opt = if url.is_empty() {
            None
        } else {
            Some(url.as_str())
        };
        state.tenant_repo.set_webhook_url(id, url_opt).await?;
    }
    if body.rate_limit_rpm.is_some() || body.concurrent_limit.is_some() {
        let current = state.tenant_repo.find_by_id(id).await?.ok_or_else(|| {
            kilat_core::domain::error::DomainError::NotFound(format!("tenant {id}"))
        })?;
        let rpm = body.rate_limit_rpm.unwrap_or(current.rate_limit_rpm);
        let conc = body.concurrent_limit.unwrap_or(current.concurrent_limit);
        state.tenant_repo.set_limits(id, rpm, conc).await?;
    }
    Ok(Json(serde_json::json!({ "updated": true })))
}

#[utoipa::path(post, path = "/api/v1/admin/tenants/{id}/regenerate-key", tag = "Admin",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Tenant ID")),
    responses((status = 200, body = ApiKeyResponse)))]
pub async fn regenerate_key(
    _admin: AdminAuth,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ApiKeyResponse>> {
    let api_key = state.tenant_repo.regenerate_api_key(id).await?;
    Ok(Json(ApiKeyResponse { api_key }))
}
