use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::company_contact::{
    is_known_abroad, CompanySite, ContactFind, ContactPage, FoundAddress,
};
use kilat_core::domain::entity::Job;
use kilat_core::domain::error::DomainError;
use kilat_sources::collect::{build_contact_request, read_contact};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use super::super::get_repository;
use super::find_shop;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::job_wait::wait_for_job;
use crate::http::marketing::site_reader::start_page_job;
use crate::http::AppState;

const CONTACT_TIMEOUT: Duration = Duration::from_mins(1);
const DAILY_LOOKS: i64 = 100;

#[derive(Debug, Clone, Copy, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContactState {
    Found,
    Missing,
    Closed,
    Abroad,
    Unread,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct CompanyContact {
    pub state: ContactState,
    pub address: Option<String>,
    pub page: Option<ContactPage>,
    pub page_url: Option<String>,
    pub has_refusal: bool,
}

impl CompanyContact {
    pub(super) fn build(state: ContactState) -> Self {
        Self {
            state,
            address: None,
            page: None,
            page_url: None,
            has_refusal: false,
        }
    }

    fn build_found((found, has_refusal): (FoundAddress, bool)) -> Self {
        Self {
            state: ContactState::Found,
            address: Some(found.address),
            page: Some(found.page),
            page_url: Some(found.page_url),
            has_refusal,
        }
    }
}

fn read_job(job: &Job) -> Option<CompanySite> {
    let result = job.result.as_ref()?;
    let is_blocked = result.get("blocked").and_then(Value::as_bool) == Some(true);
    let extracted = result.get("extracted").filter(|_| !is_blocked)?;
    read_contact(extracted).ok()
}

async fn read_company(
    state: &AppState,
    catalog_id: Uuid,
    domain: &str,
) -> Result<Option<CompanySite>, DomainError> {
    let request = build_contact_request(domain)?;
    let job_id = start_page_job(state, catalog_id, (domain, &request)).await?;
    let job = wait_for_job(state, job_id, CONTACT_TIMEOUT).await?;
    Ok(job.as_ref().and_then(read_job))
}

async fn take_look(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let slots = &state.marketing.brand_state.searches;
    let key = format!("contacts:{workspace_id}:{}", Utc::now().date_naive());
    if slots.try_take_slot(&key, DAILY_LOOKS).await? {
        return Ok(());
    }
    Err(DomainError::QuotaExceeded(format!(
        "kilat looked for {DAILY_LOOKS} addresses today. This is the highest number. Go on tomorrow, or write the address yourself."
    )))
}

#[utoipa::path(post, path = "/api/v1/shops/{id}/sales/contact", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Shop ID")),
    responses((status = 200, body = CompanyContact, description = "The general email address on the website of this shop, and the page that shows it"),
              (status = 402, description = "100 looks in one day"),
              (status = 404, description = "Not found")))]
pub async fn find_contact(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyContact>> {
    let (reader, shop) = find_shop(&state, &member, id).await?;
    let domain = &shop.details.domain;
    if is_known_abroad(shop.details.country.as_deref(), domain) {
        return Ok(Json(CompanyContact::build(ContactState::Abroad)));
    }
    let (contact, _) = find_site_contact(&state, (&member, reader.catalog_id), domain).await?;
    Ok(Json(contact))
}

pub(super) async fn find_site_contact(
    state: &AppState,
    (member, catalog_id): (&WorkspaceMember, Uuid),
    domain: &str,
) -> Result<(CompanyContact, Option<String>), DomainError> {
    take_look(state, member.workspace_id).await?;
    let site = read_company(state, catalog_id, domain).await;
    let site = site
        .inspect_err(|error| tracing::warn!(%error, "The website of a company was not read."))
        .unwrap_or_default();
    let Some(site) = site else {
        return Ok((CompanyContact::build(ContactState::Unread), None));
    };
    let contact = match site.find_contact(domain) {
        ContactFind::Found(found) => {
            let book = get_repository(state).load_address(member.workspace_id, &found.address);
            let has_refusal = book.await?.has_no;
            CompanyContact::build_found((found, has_refusal))
        }
        ContactFind::Missing => CompanyContact::build(ContactState::Missing),
        ContactFind::Closed => CompanyContact::build(ContactState::Closed),
        ContactFind::Abroad => CompanyContact::build(ContactState::Abroad),
    };
    Ok((contact, site.name))
}
