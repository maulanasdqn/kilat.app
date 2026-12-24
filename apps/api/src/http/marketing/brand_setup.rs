use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use kilat_core::domain::brand_profile::BrandDetails;
use kilat_core::domain::brand_site::{build_told_details, SiteItem, SiteProfile};
use kilat_core::domain::country::find_country;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::shop::{Shop, ShopReader};
use kilat_core::domain::shop_list::{ShopProductFilter, ShopProductSort};
use kilat_sources::collect::{build_site_request, read_site, validate_shop_domain};
use serde::Deserialize;

use super::brand::{load_brand, Brand};
use super::brand_search::start_search;
use super::brand_voice::load_voice;
use super::collect::{find_tenant, run_page};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const SITE_TIMEOUT: Duration = Duration::from_secs(40);
const SITE_ITEMS: i64 = 60;
const MAX_SITE_READS: i64 = 8;
const NO_SITE: &str =
    "We could not read this website. Check the address, or tell us what you sell.";
const BAD_ADDRESS: &str = "Write the address of your website, such as yourshop.com.";
const TOO_MANY_READS: &str = "You tried many addresses. Tell us what you sell instead.";
const EMPTY_BRAND: &str = "Write the name of your brand and what you sell.";

#[derive(Deserialize, utoipa::ToSchema)]
pub struct SiteRequest {
    pub address: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ToldRequest {
    pub name: String,
    pub offer: String,
}

fn is_private(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(ip) => {
            ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified()
        }
        IpAddr::V6(ip) => {
            let first = ip.segments()[0];
            let is_local = (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80;
            ip.is_loopback() || ip.is_unspecified() || is_local
        }
    }
}

async fn validate_public(domain: &str) -> Result<(), DomainError> {
    let Ok(addresses) = tokio::net::lookup_host((domain, 443)).await else {
        return Ok(());
    };
    let mut addresses = addresses.map(|address| address.ip().to_canonical());
    if addresses.any(is_private) {
        return Err(DomainError::InvalidInput(NO_SITE.to_string()));
    }
    Ok(())
}

async fn read_known_shop(state: &AppState, shop: &Shop) -> ApiResult<SiteProfile> {
    let filter = ShopProductFilter {
        list: ListFilter {
            source: None,
            search: None,
            page: 1,
            per_page: SITE_ITEMS,
        },
        sort: ShopProductSort::default(),
    };
    let products = state
        .marketing
        .shops
        .list_shop_products(shop, &filter)
        .await?;
    let titles = products.items.into_iter().map(|row| row.details.title);
    let kinds = shop.details.niches.iter().cloned();
    let details = &shop.details;
    Ok(SiteProfile {
        name: Some(details.name.clone()),
        description: details.description.clone(),
        country: details.country.clone(),
        items: titles
            .chain(kinds)
            .map(|title| SiteItem { title, kind: None })
            .collect(),
        ..SiteProfile::default()
    })
}

async fn read_open_site(
    state: &AppState,
    reader: ShopReader,
    domain: &str,
) -> ApiResult<SiteProfile> {
    let brands = &state.marketing.brands;
    let reads = brands.find_brand(reader.workspace_id).await?.site_reads;
    if reads >= MAX_SITE_READS {
        return Err(DomainError::InvalidInput(TOO_MANY_READS.to_string()).into());
    }
    brands.add_site_read(reader.workspace_id).await?;
    validate_public(domain).await?;
    let tenant = find_tenant(state, reader.catalog_id).await?;
    let request = build_site_request(domain)?;
    let page = run_page(state, &tenant, (&request, SITE_TIMEOUT)).await?;
    let site = page.ok().and_then(|(_, value)| read_site(&value).ok());
    site.ok_or_else(|| DomainError::InvalidInput(NO_SITE.to_string()).into())
}

async fn save_start(
    state: &Arc<AppState>,
    member: &WorkspaceMember,
    (details, country): (&BrandDetails, Option<String>),
) -> ApiResult<Json<Brand>> {
    let workspace_id = member.workspace_id;
    let brands = &state.marketing.brands;
    let has_countries = !brands.find_brand(workspace_id).await?.countries.is_empty();
    let country = country.and_then(|code| find_country(&code));
    if let Some(country) = country.filter(|_| !has_countries) {
        let codes = [country.code.to_string()];
        brands.save_countries(workspace_id, &codes).await?;
    }
    brands.save_details(workspace_id, details).await?;
    start_search(state, member).await;
    load_brand(state, workspace_id).await
}

#[utoipa::path(post, path = "/api/v1/brand/site", tag = "Brand", security(("api_key" = [])),
    request_body = SiteRequest,
    responses((status = 200, body = Brand),
              (status = 400, description = "kilat could not read this website")))]
pub async fn read_brand_site(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Json(body): Json<SiteRequest>,
) -> ApiResult<Json<Brand>> {
    let reader = member.build_reader()?;
    let domain = validate_shop_domain(&body.address)
        .map_err(|_| DomainError::InvalidInput(BAD_ADDRESS.to_string()))?;
    let shops = &state.marketing.shops;
    let site = match shops.find_shop_domain(reader.catalog_id, &domain).await? {
        Some(shop) => read_known_shop(&state, &shop).await?,
        None => read_open_site(&state, reader, &domain).await?,
    };
    let voice = load_voice(&state, member.workspace_id, (&domain, &site)).await;
    let details = voice.build_details(site.build_details(&domain));
    save_start(&state, &member, (&details, site.country)).await
}

#[utoipa::path(post, path = "/api/v1/brand/told", tag = "Brand", security(("api_key" = [])),
    request_body = ToldRequest,
    responses((status = 200, body = Brand), (status = 400, description = "An answer is empty")))]
pub async fn start_told_brand(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Json(body): Json<ToldRequest>,
) -> ApiResult<Json<Brand>> {
    let details = build_told_details(&body.name, &body.offer);
    if details.name.is_empty() || details.offer.is_empty() {
        return Err(DomainError::InvalidInput(EMPTY_BRAND.to_string()).into());
    }
    save_start(&state, &member, (&details, None)).await
}
