use std::sync::Arc;

use axum::extract::{Query, State};
use kilat_core::domain::ad_list::{Advertiser, AdvertiserFilter, AdvertiserSort};
use kilat_core::domain::brand_follow::BrandScope;
use kilat_core::domain::shop::ShopReader;
use serde::Deserialize;

use super::brand_follows::load_follows;
use super::{read_countries, PageQuery};
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::pagination::{build_page_reply, PageCount};
use crate::http::AppState;
use paginator_axum::PaginatedJson;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct AdvertiserQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub q: Option<String>,
    pub sort: Option<AdvertiserSort>,
    pub country: Option<String>,
    pub followed: Option<bool>,
}

impl AdvertiserQuery {
    pub(super) async fn load_filter(
        &self,
        state: &AppState,
        reader: ShopReader,
    ) -> ApiResult<AdvertiserFilter> {
        let page = PageQuery {
            page: self.page,
            per_page: self.per_page,
            source: None,
            q: self.q.clone(),
        };
        let scope = match self.followed {
            None => BrandScope::All,
            Some(true) => BrandScope::Only(load_follows(state, reader.workspace_id).await?),
            Some(false) => BrandScope::Except(load_follows(state, reader.workspace_id).await?),
        };
        Ok(AdvertiserFilter {
            sort: self.sort.unwrap_or_default(),
            countries: read_countries(self.country.as_ref())?,
            scope,
            ..AdvertiserFilter::build_default(page.to_filter())
        })
    }
}

#[utoipa::path(get, path = "/api/v1/advertisers", tag = "Marketing",
    security(("api_key" = [])), params(AdvertiserQuery),
    responses((status = 200, body = crate::http::openapi::PaginatedAdvertisers)))]
pub async fn list_advertisers(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<AdvertiserQuery>,
) -> ApiResult<PaginatedJson<Advertiser>> {
    let filter = query.load_filter(&state, reader.0).await?;
    let repository = &state.marketing.repository;
    let page = repository
        .list_advertisers(reader.catalog_id(), &filter)
        .await?;
    let list = &filter.list;
    let count = PageCount {
        page: list.page,
        per_page: list.per_page,
        total: page.total,
    };
    Ok(build_page_reply(page.items, count))
}
