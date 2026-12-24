use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::ad_fit::{AdFit, HiddenAd};
use kilat_core::domain::ad_list::{AdFilter, AdSort, AdvertiserFilter};
use kilat_core::domain::brand_follow::BrandScope;
use kilat_core::domain::brand_news::{build_brand_news, BrandNews};
use kilat_core::domain::brand_taste::{build_fitting_ads, BrandTaste, FittingAd};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::Ad;
use kilat_core::domain::product_type::TypeMatcher;
use kilat_core::domain::shop::ShopReader;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_follows::load_follows;
use super::{build_missing_error, MAX_PER_PAGE};
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::AppState;

const DEFAULT_FITTING: usize = 10;
const MAX_FITTING: usize = 50;
const MAX_NEWS: usize = 3;
const MAX_TYPE_NAMES: usize = 12;

#[derive(Deserialize, utoipa::IntoParams)]
pub struct FitQuery {
    pub limit: Option<usize>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct FittingPage {
    pub total: usize,
    pub items: Vec<FittingAd>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct HideRequest {
    pub ad_id: Uuid,
}

pub fn build_first_page() -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: MAX_PER_PAGE,
    }
}

pub async fn load_taste(state: &AppState, reader: ShopReader) -> ApiResult<BrandTaste> {
    let marketing = &state.marketing;
    let profile = marketing.brands.find_brand(reader.workspace_id).await?;
    let hidden = marketing
        .brands
        .list_hidden_ads(reader.workspace_id)
        .await?;
    let follows = load_follows(state, reader.workspace_id).await?;
    let mut rivals = follows.names.clone();
    if !follows.shop_ids.is_empty() {
        let filter = AdvertiserFilter {
            scope: BrandScope::Only(follows),
            ..AdvertiserFilter::build_default(build_first_page())
        };
        let repository = &marketing.repository;
        let page = repository
            .list_advertisers(reader.catalog_id, &filter)
            .await?;
        rivals.extend(page.items.into_iter().map(|row| row.brand));
    }
    Ok(BrandTaste {
        matcher: TypeMatcher::build(&profile.details.product_types),
        countries: profile.countries,
        own_name: profile.details.name,
        own_domain: profile.details.website,
        rivals,
        hidden,
    })
}

async fn load_ads(
    state: &AppState,
    catalog_id: Uuid,
    (sort, fit, countries): (AdSort, AdFit, Vec<String>),
) -> ApiResult<Vec<Ad>> {
    if fit == AdFit::default() {
        return Ok(Vec::new());
    }
    let filter = AdFilter {
        sort,
        countries,
        fit: Some(fit),
        ..AdFilter::build_default(build_first_page())
    };
    let page = state
        .marketing
        .repository
        .list_ads(catalog_id, &filter)
        .await?;
    Ok(page.items)
}

pub async fn load_fitting(
    state: &AppState,
    catalog_id: Uuid,
    taste: &BrandTaste,
) -> ApiResult<Vec<FittingAd>> {
    let types = AdFit::build_types(&taste.matcher);
    let brands = AdFit::build_brands(&taste.rivals);
    let near = taste.countries.clone();
    let (mut ads, near_ads) = tokio::try_join!(
        load_ads(state, catalog_id, (AdSort::Running, brands, Vec::new())),
        load_ads(state, catalog_id, (AdSort::Running, types, near)),
    )?;
    ads.extend(near_ads);
    Ok(build_fitting_ads(ads, taste))
}

#[utoipa::path(get, path = "/api/v1/brand/ads", tag = "Brand", security(("api_key" = [])),
    params(FitQuery), responses((status = 200, body = FittingPage)))]
pub async fn list_brand_ads(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
    Query(query): Query<FitQuery>,
) -> ApiResult<Json<FittingPage>> {
    let taste = load_taste(&state, reader.0).await?;
    let mut items = load_fitting(&state, reader.catalog_id(), &taste).await?;
    let total = items.len();
    items.truncate(query.limit.unwrap_or(DEFAULT_FITTING).min(MAX_FITTING));
    Ok(Json(FittingPage { total, items }))
}

#[utoipa::path(get, path = "/api/v1/brand/news", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = Vec<BrandNews>)))]
pub async fn list_brand_news(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<BrandNews>>> {
    let taste = load_taste(&state, reader.0).await?;
    let brands = AdFit::build_brands(&taste.rivals);
    let filter = (AdSort::Newest, brands, Vec::new());
    let ads = load_ads(&state, reader.catalog_id(), filter).await?;
    let mut news = build_brand_news(ads, &taste, Utc::now());
    news.truncate(MAX_NEWS);
    Ok(Json(news))
}

#[utoipa::path(get, path = "/api/v1/brand/types", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = Vec<String>)))]
pub async fn list_type_names(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<String>>> {
    let marketing = &state.marketing;
    let brand = marketing.brands.find_brand(reader.0.workspace_id).await?;
    let repository = &marketing.repository;
    let mut names = repository
        .list_ad_types(reader.catalog_id(), &brand.countries)
        .await?;
    names.truncate(MAX_TYPE_NAMES);
    Ok(Json(names))
}

#[utoipa::path(post, path = "/api/v1/brand/hidden", tag = "Brand", security(("api_key" = [])),
    request_body = HideRequest,
    responses((status = 204, description = "kilat shows fewer ads like this"),
              (status = 404, description = "Not found")))]
pub async fn hide_brand_ad(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Json(body): Json<HideRequest>,
) -> ApiResult<StatusCode> {
    let marketing = &state.marketing;
    let catalog_id = member.build_reader()?.catalog_id;
    let found = marketing.repository.find_ad(catalog_id, body.ad_id).await?;
    let ad = found.ok_or_else(|| build_missing_error("ad", body.ad_id))?;
    let profile = marketing.brands.find_brand(member.workspace_id).await?;
    let mut types = ad.product_types.iter();
    let hidden = HiddenAd {
        ad_id: ad.id,
        brand: ad.details.brand.clone().unwrap_or_default(),
        product_type: types
            .find(|name| profile.details.product_types.contains(name))
            .cloned(),
    };
    marketing
        .brands
        .save_hidden_ad(member.workspace_id, &hidden)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
