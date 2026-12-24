use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use kilat_core::domain::ad_list::{
    AdFilter, AdMedia, AdSort, Advertiser, AdvertiserFilter, AdvertiserSort,
};
use kilat_core::domain::marketing::Ad;
use serde::Deserialize;

use super::{find_trimmed_text, PageQuery};
use crate::http::auth::AuthenticatedTenant;
use crate::http::error::ApiResult;
use crate::http::pagination::{PaginatedResponse, PaginationMeta};
use crate::http::AppState;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct AdQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub source: Option<String>,
    pub q: Option<String>,
    pub sort: Option<AdSort>,
    pub media: Option<AdMedia>,
    pub domain: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct AdvertiserQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub q: Option<String>,
    pub sort: Option<AdvertiserSort>,
}

impl AdQuery {
    pub(super) fn to_filter(&self) -> AdFilter {
        let page = PageQuery {
            page: self.page,
            per_page: self.per_page,
            source: self.source.clone(),
            q: self.q.clone(),
        };
        AdFilter {
            list: page.to_filter(),
            sort: self.sort.unwrap_or_default(),
            media: self.media.unwrap_or_default(),
            domain: find_trimmed_text(self.domain.as_ref()).map(|domain| domain.to_lowercase()),
        }
    }
}

impl AdvertiserQuery {
    pub(super) fn to_filter(&self) -> AdvertiserFilter {
        let page = PageQuery {
            page: self.page,
            per_page: self.per_page,
            source: None,
            q: self.q.clone(),
        };
        AdvertiserFilter {
            list: page.to_filter(),
            sort: self.sort.unwrap_or_default(),
        }
    }
}

#[utoipa::path(get, path = "/api/v1/ads", tag = "Marketing",
    security(("api_key" = [])), params(AdQuery),
    responses((status = 200, body = crate::http::openapi::PaginatedAds)))]
pub async fn list_ads(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<AdQuery>,
) -> ApiResult<Json<PaginatedResponse<Ad>>> {
    let filter = query.to_filter();
    let page = state
        .marketing
        .repository
        .list_ads(tenant.0.id, &filter)
        .await?;
    let list = &filter.list;
    let pagination = PaginationMeta::new(list.page, list.per_page, page.total);
    Ok(Json(PaginatedResponse::new(page.items, pagination)))
}

#[utoipa::path(get, path = "/api/v1/advertisers", tag = "Marketing",
    security(("api_key" = [])), params(AdvertiserQuery),
    responses((status = 200, body = crate::http::openapi::PaginatedAdvertisers)))]
pub async fn list_advertisers(
    tenant: AuthenticatedTenant,
    State(state): State<Arc<AppState>>,
    Query(query): Query<AdvertiserQuery>,
) -> ApiResult<Json<PaginatedResponse<Advertiser>>> {
    let filter = query.to_filter();
    let repository = &state.marketing.repository;
    let page = repository.list_advertisers(tenant.0.id, &filter).await?;
    let list = &filter.list;
    let pagination = PaginationMeta::new(list.page, list.per_page, page.total);
    Ok(Json(PaginatedResponse::new(page.items, pagination)))
}
