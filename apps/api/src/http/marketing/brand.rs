use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::brand_profile::{BrandDetails, BrandProfile, SetupStep};
use kilat_core::domain::brand_site::{find_language, LANGUAGES};
use kilat_core::domain::country::{find_country, validate_countries, Country, COUNTRIES};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_daily::open_brand;
use super::brand_search::start_search;
use super::follow_wishes::start_wishes;
use crate::add_request_schema;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

#[derive(Serialize, utoipa::ToSchema)]
pub struct Brand {
    #[serde(flatten)]
    pub details: BrandDetails,
    pub countries: Vec<Country>,
    pub site_read: Option<SiteReadView>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct SiteReadView {
    pub address: String,
    pub is_running: bool,
    pub problem: Option<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
}

#[derive(Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct CountriesRequest {
    #[zod(max_length(1000))]
    pub countries: Vec<String>,
}

add_request_schema!(CountriesRequest);

fn build_brand(profile: BrandProfile) -> Brand {
    let codes = profile.countries.iter();
    let now = Utc::now();
    let site_read = profile.site_read.map(|read| SiteReadView {
        is_running: read.is_running(now),
        problem: read.find_problem(now),
        address: read.address,
    });
    Brand {
        site_read,
        countries: codes.filter_map(|code| find_country(code)).collect(),
        details: profile.details,
    }
}

pub async fn load_brand(state: &AppState, workspace_id: Uuid) -> ApiResult<Json<Brand>> {
    let profile = state.marketing.brands.find_brand(workspace_id).await?;
    Ok(Json(build_brand(profile)))
}

#[utoipa::path(get, path = "/api/v1/countries", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = Vec<Country>)))]
pub async fn list_countries(_member: WorkspaceMember) -> Json<Vec<Country>> {
    Json(COUNTRIES.to_vec())
}

#[utoipa::path(get, path = "/api/v1/languages", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = Vec<Language>)))]
pub async fn list_languages(_member: WorkspaceMember) -> Json<Vec<Language>> {
    let languages = LANGUAGES.iter();
    Json(
        languages
            .map(|(code, name)| Language { code, name })
            .collect(),
    )
}

#[utoipa::path(get, path = "/api/v1/brand", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = Brand)))]
pub async fn find_brand(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Brand>> {
    let profile = state
        .marketing
        .brands
        .find_brand(member.workspace_id)
        .await?;
    if let Ok(reader) = member.build_reader() {
        open_brand(&state, reader, &profile).await;
        if member.is_confirmed && profile.is_new_visit(Utc::now()) {
            start_wishes(&state, reader).await;
        }
    }
    Ok(Json(build_brand(profile)))
}

#[utoipa::path(put, path = "/api/v1/brand", tag = "Brand", security(("api_key" = [])),
    request_body = BrandDetails,
    responses((status = 200, body = Brand),
              (status = 400, description = "The name, the offer or the product type is missing")))]
pub async fn save_brand(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<BrandDetails>,
) -> ApiResult<Json<Brand>> {
    let brands = &state.marketing.brands;
    let old = brands.find_brand(member.workspace_id).await?.details;
    let language = body.language.as_deref().and_then(find_language);
    let details = BrandDetails {
        language: language.map(str::to_string),
        website: old.website,
        logo_url: old.logo_url,
        colors: old.colors,
        ..body
    }
    .build_clean();
    details.validate_full()?;
    brands.save_details(member.workspace_id, &details).await?;
    if !matches!(details.step, SetupStep::Start | SetupStep::Check) {
        start_search(&state, &member).await;
    }
    load_brand(&state, member.workspace_id).await
}

#[utoipa::path(put, path = "/api/v1/brand/countries", tag = "Brand",
    security(("api_key" = [])), request_body = CountriesRequest,
    responses((status = 200, body = Brand),
              (status = 400, description = "An unknown country, or more than 3 countries")))]
pub async fn save_brand_countries(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<CountriesRequest>,
) -> ApiResult<Json<Brand>> {
    let countries = validate_countries(body.countries.iter().map(String::as_str))?;
    let brands = &state.marketing.brands;
    brands
        .save_countries(member.workspace_id, &countries)
        .await?;
    start_search(&state, &member).await;
    load_brand(&state, member.workspace_id).await
}
