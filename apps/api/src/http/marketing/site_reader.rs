use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use kilat_core::domain::brand_site::{SiteItem, SiteProfile};
use kilat_core::domain::entity::{Job, ScrapeJobRequest};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::post_picture::PostPicture;
use kilat_core::domain::shop::{Shop, ShopReader};
use kilat_core::domain::shop_list::{ShopProductFilter, ShopProductSort};
use kilat_core::domain::site_read::{SiteRead, MISSING_SITE};
use kilat_core::domain::source_search::PERSON_PRIORITY;
use kilat_sources::collect::{build_site_request, read_site};
use serde_json::Value;
use uuid::Uuid;

use super::brand_setup::save_start;
use super::brand_voice::load_voice;
use super::own_items::start_shop_read;
use super::source_start::{start_job, SearchStart};
use crate::http::access::WorkspaceMember;
use crate::http::job_wait::wait_for_job;
use crate::http::AppState;

const SITE_TIMEOUT: Duration = Duration::from_secs(40);
const SITE_ITEMS: i64 = 60;
const MAX_SITE_READS: i64 = 8;
const TOO_MANY_READS: &str = "You tried many addresses. Tell us what you sell instead.";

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
        return Err(DomainError::InvalidInput(MISSING_SITE.to_string()));
    }
    Ok(())
}

async fn read_known_shop(state: &AppState, shop: &Shop) -> Result<SiteProfile, DomainError> {
    let filter = ShopProductFilter {
        list: ListFilter {
            source: None,
            search: None,
            page: 1,
            per_page: SITE_ITEMS,
        },
        sort: ShopProductSort::default(),
        since: None,
        has_all_colors: true,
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

fn find_site(job: &Job) -> Option<SiteProfile> {
    let result = job.result.as_ref()?;
    let is_blocked = result.get("blocked").and_then(Value::as_bool) == Some(true);
    let extracted = result.get("extracted").filter(|_| !is_blocked)?;
    read_site(extracted).ok()
}

pub async fn start_page_job(
    state: &AppState,
    catalog_id: Uuid,
    (domain, request): (&str, &ScrapeJobRequest),
) -> Result<Uuid, DomainError> {
    validate_public(domain).await?;
    let start = SearchStart {
        priority: PERSON_PRIORITY,
        tries: 1,
    };
    let job = start_job(state, catalog_id, (request, start)).await?;
    Ok(job.id)
}

pub async fn start_site_job(
    state: &AppState,
    catalog_id: Uuid,
    domain: &str,
) -> Result<Uuid, DomainError> {
    start_page_job(state, catalog_id, (domain, &build_site_request(domain)?)).await
}

pub async fn wait_for_site(state: &AppState, job_id: Uuid) -> Result<SiteProfile, DomainError> {
    let finished = wait_for_job(state, job_id, SITE_TIMEOUT).await?;
    let site = finished.as_ref().and_then(find_site);
    site.ok_or_else(|| DomainError::InvalidInput(MISSING_SITE.to_string()))
}

async fn read_open_site(
    state: &AppState,
    reader: ShopReader,
    domain: &str,
) -> Result<SiteProfile, DomainError> {
    let brands = &state.marketing.brands;
    let reads = brands.find_brand(reader.workspace_id).await?.site_reads;
    if reads >= MAX_SITE_READS {
        return Err(DomainError::InvalidInput(TOO_MANY_READS.to_string()));
    }
    brands.add_site_read(reader.workspace_id).await?;
    let job_id = start_site_job(state, reader.catalog_id, domain).await?;
    if let Err(error) = start_shop_read(state, reader, domain).await {
        tracing::warn!(%error, "The read of the products did not start.");
    }
    wait_for_site(state, job_id).await
}

async fn is_wanted(
    state: &AppState,
    workspace_id: Uuid,
    read: &SiteRead,
) -> Result<bool, DomainError> {
    let brands = &state.marketing.brands;
    let saved = brands.find_brand(workspace_id).await?.site_read;
    Ok(saved.is_some_and(|saved| saved.address == read.address))
}

async fn load_site(
    state: &AppState,
    reader: ShopReader,
    domain: &str,
) -> Result<SiteProfile, DomainError> {
    let shops = &state.marketing.shops;
    match shops.find_shop_domain(reader.catalog_id, domain).await? {
        Some(shop) => read_known_shop(state, &shop).await,
        None => read_open_site(state, reader, domain).await,
    }
}

fn list_open_pictures(state: &AppState, links: &[String]) -> Vec<PostPicture> {
    let source = &state.marketing.brand_state.site_pictures;
    let links = links.iter().filter(|url| source.can_read(url));
    links.map(|url| PostPicture::build_linked(url)).collect()
}

async fn save_site(
    state: &AppState,
    member: &WorkspaceMember,
    read: &SiteRead,
) -> Result<(), DomainError> {
    let workspace_id = member.workspace_id;
    let domain = &read.address;
    let site = load_site(state, member.build_reader()?, domain).await?;
    let voice = load_voice(state, workspace_id, (domain, &site)).await;
    let mut details = voice.build_details(site.build_details(domain));
    if site.items.is_empty() {
        details.facts = voice.build_facts().build_from_site(domain);
    }
    if !is_wanted(state, workspace_id, read).await? {
        return Ok(());
    }
    save_start(state, member, (&details, site.country)).await?;
    let brands = &state.marketing.brands;
    let subject = voice.build_subject();
    brands.save_subject(workspace_id, &subject).await?;
    let pictures = list_open_pictures(state, &site.pictures);
    brands.save_site_pictures(workspace_id, &pictures).await?;
    brands.save_site_read(workspace_id, None).await
}

pub async fn run_site_read(
    state: Arc<AppState>,
    member: WorkspaceMember,
    read: SiteRead,
) -> Result<(), DomainError> {
    let Err(error) = save_site(&state, &member, &read).await else {
        return Ok(());
    };
    let workspace_id = member.workspace_id;
    tracing::warn!(%workspace_id, %error, "The read of the website failed.");
    let problem = match &error {
        DomainError::InvalidInput(text) => text.clone(),
        _ => MISSING_SITE.to_string(),
    };
    if is_wanted(&state, workspace_id, &read).await? {
        let failed = SiteRead {
            problem: Some(problem),
            ..read
        };
        let brands = &state.marketing.brands;
        brands.save_site_read(workspace_id, Some(&failed)).await?;
    }
    Err(error)
}
