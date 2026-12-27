use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::ad_list::{AdFilter, AdvertiserFilter};
use kilat_core::domain::brand_follow::{
    build_followed, validate_brand_name, BrandFollows, BrandScope, FollowedBrand, MAX_FOLLOWS,
};
use kilat_core::domain::brand_site::build_domain_name;
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::shop_list::{ShopFilter, ShopSort};
use kilat_sources::collect::validate_shop_domain;
use serde::Deserialize;
use uuid::Uuid;

use super::brand_daily::start_follow;
use super::plan_end::{find_follow_limit, has_open_ads};
use super::MAX_PER_PAGE;
use crate::add_request_schema;
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const ALL_BRANDS: &str = "This number is for all your brands.";

#[derive(Deserialize, utoipa::ToSchema, utoipa::IntoParams, ZodSchema)]
pub struct BrandRequest {
    #[zod(max_length(500))]
    pub brand: String,
}

add_request_schema!(BrandRequest);

pub async fn load_follows(state: &AppState, workspace_id: Uuid) -> ApiResult<BrandFollows> {
    let marketing = &state.marketing;
    let (shop_ids, names) = tokio::try_join!(
        marketing.shops.list_tracked_ids(workspace_id),
        marketing.brands.list_followed_names(workspace_id),
    )?;
    Ok(BrandFollows { shop_ids, names })
}

pub async fn count_account_follows(
    state: &AppState,
    workspace_id: Uuid,
) -> ApiResult<(usize, usize)> {
    let brands = &state.accounts.brands;
    let ids = brands.list_account_brands(workspace_id).await?;
    let mut count = 0;
    for id in &ids {
        count += load_follows(state, *id).await?.count();
    }
    Ok((count, ids.len()))
}

pub async fn load_follow_limit(state: &AppState, reader: ShopReader) -> ApiResult<(usize, String)> {
    let Some((plan, limit)) = find_follow_limit(state, reader).await? else {
        let message = format!("You follow {MAX_FOLLOWS} brands. Unfollow one first.");
        return Ok((MAX_FOLLOWS, message));
    };
    let start = match plan {
        PlanKind::Trial => format!("In the free trial, you can follow {limit} competitors."),
        PlanKind::Starter => format!("Starter follows {limit} competitors. Pro follows more."),
        PlanKind::Pro => format!("Pro follows {limit} competitors."),
    };
    let limit = usize::try_from(limit).unwrap_or_default();
    Ok((limit, format!("{start} Unfollow one first.")))
}

pub async fn has_follow_room(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<bool, DomainError> {
    if !has_open_ads(state, member).await? {
        return Ok(false);
    }
    let found = validate_follow_room(state, member.build_reader()?).await;
    match found.map_err(|error| error.0) {
        Ok(()) => Ok(true),
        Err(DomainError::QuotaExceeded(_)) => Ok(false),
        Err(error) => Err(error),
    }
}

pub async fn validate_follow_room(state: &AppState, reader: ShopReader) -> ApiResult<()> {
    if reader.workspace_id == reader.catalog_id {
        return Ok(());
    }
    let (count, brand_count) = count_account_follows(state, reader.workspace_id).await?;
    let (limit, message) = load_follow_limit(state, reader).await?;
    if count < limit {
        return Ok(());
    }
    if brand_count > 1 {
        let message = format!("{message} {ALL_BRANDS}");
        return Err(DomainError::QuotaExceeded(message).into());
    }
    Err(DomainError::QuotaExceeded(message).into())
}

fn build_all_rows() -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: MAX_PER_PAGE,
    }
}

#[utoipa::path(get, path = "/api/v1/brands/followed", tag = "Brand",
    security(("api_key" = [])), responses((status = 200, body = Vec<FollowedBrand>)))]
pub async fn list_followed_brands(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<FollowedBrand>>> {
    let reader = CatalogReader(member.build_reader()?);
    let follows = load_follows(&state, reader.0.workspace_id).await?;
    if follows.count() == 0 {
        return Ok(Json(Vec::new()));
    }
    let shop_filter = ShopFilter {
        list: build_all_rows(),
        country: None,
        sort: ShopSort::default(),
        niche: None,
        opened_after: None,
        is_tracked_only: true,
        hidden_domains: Vec::new(),
        fit: None,
    };
    let names = follows.names.clone();
    let brand_filter = AdvertiserFilter {
        scope: BrandScope::Only(follows),
        ..AdvertiserFilter::build_default(build_all_rows())
    };
    let marketing = &state.marketing;
    let (shops, brands) = tokio::try_join!(
        marketing.shops.list_shops(reader.0, &shop_filter),
        marketing
            .repository
            .list_advertisers(reader.catalog_id(), &brand_filter),
    )?;
    Ok(Json(build_followed(&shops.items, &names, &brands.items)))
}

async fn find_brand_name(state: &AppState, catalog_id: Uuid, text: String) -> ApiResult<String> {
    let Ok(domain) = validate_shop_domain(&text) else {
        return Ok(text);
    };
    let marketing = &state.marketing;
    if let Some(shop) = marketing
        .shops
        .find_shop_domain(catalog_id, &domain)
        .await?
    {
        return Ok(shop.details.name);
    }
    let domain = domain.trim_start_matches("www.").to_string();
    let filter = AdFilter {
        domain: Some(domain.clone()),
        ..AdFilter::build_default(build_all_rows())
    };
    let page = marketing.repository.list_ads(catalog_id, &filter).await?;
    let mut names = page.items.into_iter().filter_map(|ad| ad.details.brand);
    Ok(names.next().unwrap_or_else(|| build_domain_name(&domain)))
}

#[utoipa::path(post, path = "/api/v1/brands/followed", tag = "Brand",
    security(("api_key" = [])), request_body = BrandRequest,
    responses((status = 204, description = "The workspace follows the brand"),
              (status = 402, description = "The workspace follows the highest number of brands")))]
pub async fn save_followed_brand(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<BrandRequest>,
) -> ApiResult<StatusCode> {
    let reader = member.build_reader()?;
    let name = validate_brand_name(&body.brand)?;
    let name = find_brand_name(&state, reader.catalog_id, name).await?;
    validate_follow_room(&state, reader).await?;
    let brands = &state.marketing.brands;
    brands
        .save_followed_name(member.workspace_id, &name)
        .await?;
    start_follow(&state, reader, &name).await;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/api/v1/brands/followed", tag = "Brand",
    security(("api_key" = [])), params(BrandRequest),
    responses((status = 204, description = "The workspace does not follow the brand")))]
pub async fn delete_followed_brand(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<BrandRequest>,
) -> ApiResult<StatusCode> {
    let brands = &state.marketing.brands;
    brands
        .delete_followed_name(member.workspace_id, &query.brand)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
