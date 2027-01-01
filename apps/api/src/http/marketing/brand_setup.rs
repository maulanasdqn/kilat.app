use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::http::header::ACCEPT_LANGUAGE;
use axum::http::HeaderMap;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::brand_profile::BrandDetails;
use kilat_core::domain::brand_site::SiteProfile;
use kilat_core::domain::brand_subject::SubjectWords;
use kilat_core::domain::country::find_country;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::launch::read_browser_language;
use kilat_core::domain::site_read::{SiteRead, MISSING_SITE};
use kilat_core::domain::told_brand::{find_zone_country, ToldBrand};
use kilat_sources::collect::validate_shop_domain;
use serde::Deserialize;

use super::brand::{load_brand, Brand};
use super::brand_search::start_search;
use super::site_reader::run_site_read;
use crate::add_request_schema;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const BAD_ADDRESS: &str = "Write the address of your website, such as yourshop.com.";
const EMPTY_BRAND: &str = "Write the name of your brand and what you sell.";

#[derive(Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct SiteRequest {
    #[zod(max_length(16384))]
    pub address: String,
}

add_request_schema!(SiteRequest);

#[derive(Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct ToldRequest {
    #[zod(max_length(500))]
    pub name: String,
    #[zod(max_length(100000))]
    pub offer: String,
    #[zod(max_length(500))]
    pub way_to_buy: Option<String>,
}

add_request_schema!(ToldRequest);

pub(super) async fn save_start(
    state: &AppState,
    member: &WorkspaceMember,
    (details, site): (&BrandDetails, &SiteProfile),
) -> Result<(), DomainError> {
    let workspace_id = member.workspace_id;
    let brands = &state.marketing.brands;
    let old = brands.find_brand(workspace_id).await?;
    if let Some(writing) = old.build_first_writing() {
        brands.save_writing(workspace_id, &writing).await?;
    }
    let country = site.country.as_deref().and_then(find_country);
    if let Some(country) = country.filter(|_| old.countries.is_empty()) {
        let codes = [country.code.to_string()];
        brands.save_countries(workspace_id, &codes).await?;
    }
    let codes = &site.ship_countries;
    brands.save_ship_countries(workspace_id, codes).await?;
    let details = details.clone().build_with_old(&old.details);
    brands.save_details(workspace_id, &details).await?;
    start_search(state, member).await;
    Ok(())
}

#[utoipa::path(post, path = "/api/v1/brand/site", tag = "Brand", security(("api_key" = [])),
    request_body = SiteRequest,
    responses((status = 200, body = Brand),
              (status = 400, description = "kilat could not read this website")))]
pub async fn read_brand_site(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<SiteRequest>,
) -> ApiResult<Json<Brand>> {
    let domain = validate_shop_domain(&body.address)
        .map_err(|_| DomainError::InvalidInput(BAD_ADDRESS.to_string()))?;
    let workspace_id = member.workspace_id;
    let brands = &state.marketing.brands;
    let old = brands.find_brand(workspace_id).await?.site_read;
    let is_joined = old.is_some_and(|old| old.address == domain && old.is_running(Utc::now()));
    if is_joined {
        return load_brand(&state, workspace_id).await;
    }
    let read = SiteRead::build(&domain);
    brands.save_site_read(workspace_id, Some(&read)).await?;
    let task = tokio::spawn(run_site_read(state.clone(), member, read));
    task.await
        .map_err(|_| DomainError::Upstream(MISSING_SITE.to_string()))??;
    load_brand(&state, workspace_id).await
}

#[utoipa::path(post, path = "/api/v1/brand/told", tag = "Brand", security(("api_key" = [])),
    request_body = ToldRequest,
    responses((status = 200, body = Brand), (status = 400, description = "An answer is empty")))]
pub async fn start_told_brand(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<ToldRequest>,
) -> ApiResult<Json<Brand>> {
    let language = headers.get(ACCEPT_LANGUAGE);
    let language = language.and_then(|header| header.to_str().ok());
    let told = ToldBrand {
        name: body.name,
        offer: body.offer,
        way_to_buy: body.way_to_buy.unwrap_or_default(),
        language: language.and_then(read_browser_language),
    };
    let details = told.build_details();
    if details.name.is_empty() || details.offer.is_empty() {
        return Err(DomainError::InvalidInput(EMPTY_BRAND.to_string()).into());
    }
    let brands = &state.marketing.brands;
    brands.save_site_read(member.workspace_id, None).await?;
    let zone = brands.find_brand(member.workspace_id).await?.time_zone;
    let country = zone.as_deref().and_then(find_zone_country);
    let site = SiteProfile {
        country: country.map(str::to_string),
        ..SiteProfile::default()
    };
    save_start(&state, &member, (&details, &site)).await?;
    let subject = SubjectWords::default();
    brands.save_subject(member.workspace_id, &subject).await?;
    brands.save_site_pictures(member.workspace_id, &[]).await?;
    load_brand(&state, member.workspace_id).await
}
