use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use kilat_core::domain::ad_list::AdvertiserFilter;
use kilat_core::domain::brand_follow::{BrandFollows, BrandScope};
use kilat_core::domain::brand_index::format_name_key;
use kilat_core::domain::brand_taste::{build_rivals, RivalBrand};

use super::brand_ads::{build_first_page, load_fitting, load_taste};
use crate::http::access::{CatalogReader, WorkspaceMember};
use crate::http::error::ApiResult;
use crate::http::AppState;

const MAX_RIVALS: usize = 6;

#[utoipa::path(get, path = "/api/v1/brand/rivals", tag = "Brand", security(("api_key" = [])),
    responses((status = 200, body = Vec<RivalBrand>,
        description = "Brands that sell the same type of product")))]
pub async fn list_rivals(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<RivalBrand>>> {
    let reader = CatalogReader(member.build_reader()?);
    let taste = load_taste(&state, reader.0).await?;
    let ads = load_fitting(&state, reader.catalog_id(), &taste).await?;
    let mut rivals = build_rivals(&ads, &taste, MAX_RIVALS);
    if rivals.is_empty() {
        return Ok(Json(rivals));
    }
    let names = rivals.iter().map(|rival| rival.brand.clone()).collect();
    let filter = AdvertiserFilter {
        scope: BrandScope::Only(BrandFollows {
            names,
            ..BrandFollows::default()
        }),
        ..AdvertiserFilter::build_default(build_first_page())
    };
    let repository = &state.marketing.repository;
    let page = repository
        .list_advertisers(reader.catalog_id(), &filter)
        .await?;
    for rival in &mut rivals {
        let key = format_name_key(&rival.brand);
        let mut rows = page.items.iter();
        let row = rows.find(|row| format_name_key(&row.brand) == key);
        rival.ad_count = row.map_or(rival.ad_count, |row| row.ad_count);
    }
    Ok(Json(rivals))
}
