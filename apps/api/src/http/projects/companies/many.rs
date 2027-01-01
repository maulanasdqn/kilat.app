use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use kilat_core::domain::company_contact::{build_site_name, is_known_abroad};
use kilat_core::domain::company_place::read_website;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::Project;
use kilat_core::domain::project_card::{CardFields, ProjectCard};
use kilat_core::domain::project_port::CompanyKey;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::super::cards::{build_clean, save_new_card};
use super::super::{find_project, get_repository};
use super::add::find_start;
use super::contact::{find_site_contact, CompanyContact, ContactState};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const MOST_COMPANIES: usize = 20;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CompanySearch {
    pub website: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CompanyWords {
    pub title: String,
    pub website: String,
    pub email: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CompanyList {
    pub companies: Vec<CompanyWords>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct CompanyLook {
    pub title: String,
    pub website: String,
    pub card_number: Option<i64>,
    pub contact: Option<CompanyContact>,
}

async fn find_known(
    state: &AppState,
    (member, project): (&WorkspaceMember, &Project),
    website: &str,
) -> Result<Option<ProjectCard>, DomainError> {
    let key = CompanyKey {
        shop_id: None,
        domain: website.to_string(),
    };
    let cards = get_repository(state).list_company_cards(member.workspace_id, &key);
    let mut cards = cards.await?.into_iter();
    Ok(cards.find(|card| card.project_id == project.id))
}

#[utoipa::path(post, path = "/api/v1/projects/{id}/companies/look", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Project ID")),
    request_body = CompanySearch,
    responses((status = 200, body = CompanyLook, description = "The name and the general email address of one company. A company in the project has its card number and no contact"),
              (status = 400, description = "Bad website address, or no open sales project"),
              (status = 402, description = "100 looks in one day"),
              (status = 404, description = "Not found")))]
pub async fn find_company(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<CompanySearch>,
) -> ApiResult<Json<CompanyLook>> {
    let project = find_project(&state, (&member, id)).await?;
    find_start(&project)?;
    let website = read_website(&body.website)?;
    if website.is_empty() {
        return Err(DomainError::InvalidInput("Write a website address.".to_string()).into());
    }
    if let Some(card) = find_known(&state, (&member, &project), &website).await? {
        return Ok(Json(CompanyLook {
            card_number: Some(card.number),
            title: card.fields.title,
            website,
            contact: None,
        }));
    }
    let catalog_id = member.build_reader()?.catalog_id;
    let (contact, name) = if is_known_abroad(None, &website) {
        (CompanyContact::build(ContactState::Abroad), None)
    } else {
        find_site_contact(&state, (&member, catalog_id), &website).await?
    };
    Ok(Json(CompanyLook {
        title: name.unwrap_or_else(|| build_site_name(&website)),
        website,
        card_number: None,
        contact: Some(contact),
    }))
}

async fn read_companies(
    state: &AppState,
    (member, project): (&WorkspaceMember, &Project),
    companies: Vec<CompanyWords>,
) -> Result<Vec<CardFields>, DomainError> {
    if companies.is_empty() || companies.len() > MOST_COMPANIES {
        return Err(DomainError::InvalidInput(format!(
            "Select 1 to {MOST_COMPANIES} companies."
        )));
    }
    let mut rows = Vec::new();
    for company in companies {
        let title = company.title.clone();
        let fields = CardFields {
            title: company.title,
            email: company.email,
            website: Some(company.website),
            ..CardFields::default()
        };
        let clean = build_clean(state, (member, project), &fields).await;
        rows.push(clean.map_err(|error| match error {
            DomainError::InvalidInput(text) => {
                DomainError::InvalidInput(format!("{title}: {text}"))
            }
            error => error,
        })?);
    }
    Ok(rows)
}

#[utoipa::path(post, path = "/api/v1/projects/{id}/companies", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Project ID")),
    request_body = CompanyList,
    responses((status = 201, body = Vec<ProjectCard>, description = "The new cards. A company that the project has gets no second card. kilat sends nothing"),
              (status = 400, description = "Bad name, website or email address, or more than 20 companies"),
              (status = 404, description = "Not found")))]
pub async fn add_companies(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<CompanyList>,
) -> ApiResult<(StatusCode, Json<Vec<ProjectCard>>)> {
    let project = find_project(&state, (&member, id)).await?;
    let status = find_start(&project)?;
    let rows = read_companies(&state, (&member, &project), body.companies).await?;
    let mut cards = Vec::new();
    for fields in rows {
        let website = fields.website.clone().unwrap_or_default();
        let known = find_known(&state, (&member, &project), &website);
        if !website.is_empty() && known.await?.is_some() {
            continue;
        }
        let source = ((status, None), &fields);
        let card = save_new_card(&state, (&member, &project), source).await?;
        cards.push(card.build_shown());
    }
    Ok((StatusCode::CREATED, Json(cards)))
}
