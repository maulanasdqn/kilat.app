use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::Json;
use kilat_core::domain::ad_list::{AdFilter, AdMedia, AdSort};
use kilat_core::domain::marketing::{Ad, Product, Technique};
use kilat_core::domain::product_change::{build_product_link, ProductLink};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::boards::added_ads::find_open_ad;
use super::plan_end::validate_ad_access;
use super::{build_missing_error, find_trimmed_text, read_countries, PageQuery};
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::pagination::{build_page_reply, PageCount};
use crate::http::AppState;
use paginator_axum::PaginatedJson;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct AdQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub source: Option<String>,
    pub q: Option<String>,
    pub sort: Option<AdSort>,
    pub media: Option<AdMedia>,
    pub domain: Option<String>,
    pub brand: Option<String>,
    pub min_days: Option<i64>,
    pub niche: Option<String>,
    pub product: Option<Uuid>,
    pub country: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AdDetail {
    #[serde(flatten)]
    pub ad: Ad,
    pub technique: Option<Technique>,
    pub product: Option<Product>,
}

impl AdQuery {
    pub(super) async fn load_filter(
        &self,
        state: &AppState,
        catalog_id: Uuid,
    ) -> ApiResult<AdFilter> {
        let shops = &state.marketing.shops;
        let shop_domains = match find_trimmed_text(self.niche.as_ref()) {
            Some(niche) => Some(shops.list_niche_domains(catalog_id, &niche).await?),
            None => None,
        };
        Ok(AdFilter {
            shop_domains,
            product: self.load_product_link(state, catalog_id).await?,
            countries: read_countries(self.country.as_ref())?,
            ..self.build_filter()
        })
    }

    async fn load_product_link(
        &self,
        state: &AppState,
        catalog_id: Uuid,
    ) -> ApiResult<Option<ProductLink>> {
        let Some(id) = self.product else {
            return Ok(None);
        };
        let repository = &state.marketing.repository;
        let product = repository
            .find_product(catalog_id, id)
            .await?
            .ok_or_else(|| build_missing_error("product", id))?;
        let link = build_product_link(&product);
        link.map(Some)
            .ok_or_else(|| build_missing_error("product", id).into())
    }

    fn build_filter(&self) -> AdFilter {
        let page = PageQuery {
            page: self.page,
            per_page: self.per_page,
            source: self.source.clone(),
            q: self.q.clone(),
        };
        AdFilter {
            sort: self.sort.unwrap_or_default(),
            media: self.media.unwrap_or_default(),
            domain: find_trimmed_text(self.domain.as_ref()).map(|domain| domain.to_lowercase()),
            brand: find_trimmed_text(self.brand.as_ref()),
            min_days: self.min_days.filter(|days| *days > 0),
            ..AdFilter::build_default(page.to_filter())
        }
    }
}

#[utoipa::path(get, path = "/api/v1/ads", tag = "Marketing",
    security(("api_key" = [])), params(AdQuery),
    responses((status = 200, body = crate::http::openapi::PaginatedAds)))]
pub async fn list_ads(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<AdQuery>,
) -> ApiResult<PaginatedJson<Ad>> {
    let filter = query.load_filter(&state, reader.catalog_id()).await?;
    let page = state
        .marketing
        .repository
        .list_ads(reader.catalog_id(), &filter)
        .await?;
    let list = &filter.list;
    let count = PageCount {
        page: list.page,
        per_page: list.per_page,
        total: page.total,
    };
    Ok(build_page_reply(page.items, count))
}

#[utoipa::path(get, path = "/api/v1/ads/{id}", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Ad ID")),
    responses((status = 200, body = AdDetail), (status = 404, description = "Not found")))]
pub async fn find_ad(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<AdDetail>> {
    let reader = member.build_reader()?;
    validate_ad_access(&state, (&member, id)).await?;
    let repository = &state.marketing.repository;
    let found = find_open_ad(&state, reader, id).await?;
    let ad = found.ok_or_else(|| build_missing_error("ad", id))?;
    let technique = repository.find_ad_technique(ad.tenant_id, id).await?;
    let product = repository.find_ad_product(&ad).await?;
    Ok(Json(AdDetail {
        ad,
        technique,
        product,
    }))
}

#[utoipa::path(get, path = "/api/v1/ads/{id}/versions", tag = "Marketing",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Ad ID")),
    responses((status = 200, body = Vec<Ad>), (status = 404, description = "Not found")))]
pub async fn list_ad_versions(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<Ad>>> {
    let repository = &state.marketing.repository;
    let versions = repository.list_versions(reader.catalog_id(), id).await?;
    if versions.is_empty() {
        return Err(build_missing_error("ad", id).into());
    }
    Ok(Json(versions))
}
