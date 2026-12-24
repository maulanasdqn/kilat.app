use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use kilat_core::domain::brand_profile::BrandProfile;
use kilat_core::domain::country::{find_country, validate_countries, Country, COUNTRIES};
use serde::{Deserialize, Serialize};

use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct Brand {
    pub countries: Vec<Country>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CountriesRequest {
    pub countries: Vec<String>,
}

fn build_brand(profile: &BrandProfile) -> Brand {
    let codes = profile.countries.iter();
    Brand {
        countries: codes.filter_map(|code| find_country(code)).collect(),
    }
}

#[utoipa::path(get, path = "/api/v1/countries", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = Vec<Country>)))]
pub async fn list_countries(_member: WorkspaceMember) -> Json<Vec<Country>> {
    Json(COUNTRIES.to_vec())
}

#[utoipa::path(get, path = "/api/v1/brand", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = Brand)))]
pub async fn find_brand(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Brand>> {
    let brands = &state.marketing.brands;
    let profile = brands.find_brand(member.workspace_id).await?;
    Ok(Json(build_brand(&profile)))
}

#[utoipa::path(put, path = "/api/v1/brand/countries", tag = "Brand",
    security(("api_key" = [])), request_body = CountriesRequest,
    responses((status = 200, body = Brand),
              (status = 400, description = "An unknown country, or more than 3 countries")))]
pub async fn save_brand_countries(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Json(body): Json<CountriesRequest>,
) -> ApiResult<Json<Brand>> {
    let countries = validate_countries(body.countries.iter().map(String::as_str))?;
    let brands = &state.marketing.brands;
    brands
        .save_countries(member.workspace_id, &countries)
        .await?;
    let profile = brands.find_brand(member.workspace_id).await?;
    Ok(Json(build_brand(&profile)))
}
