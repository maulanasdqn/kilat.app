use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use kilat_core::application::team::WantedPerson;
use kilat_core::domain::account::{MemberRole, SignedIn};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::team::{TeamInvite, TRIAL_PEOPLE};
use kilat_core::domain::yes_guest::YesGuest;
use kilat_core::domain::yes_rule::YesRule;
use serde::Serialize;
use uuid::Uuid;

use super::access::load_signed_in;
use super::account_requests::EmailRequest;
use super::brand_room::find_first_brand;
use super::error::ApiResult;
use super::marketing::post_review::rule::load_yes_rule;
use super::{team_guest, team_invite, AppState};

const OWNER_ONLY: &str = "Only the owner changes the team. Ask the owner for this.";
const INVITES_CLOSED: &str = "The server has no mail service. Set it before you invite a person.";
pub const A_BRAND: &str = "a brand";

#[derive(Serialize, utoipa::ToSchema)]
pub struct TeamPersonView {
    pub id: Uuid,
    pub email: String,
    pub role: String,
    pub is_you: bool,
    pub has_weekly: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct TeamView {
    pub people: Vec<TeamPersonView>,
    pub invites: Vec<TeamInvite>,
    pub max: i64,
    pub can_invite: bool,
    pub yes_rule: YesRule,
    pub guests: Vec<YesGuest>,
    pub can_add_guest: bool,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/account/team", get(get_team))
        .route("/account/team/invites", post(send_invite))
        .route("/account/team/invites/{id}", delete(delete_invite))
        .route("/account/team/people/{id}", delete(remove_person))
        .merge(team_invite::build_routes())
        .merge(team_guest::build_routes())
}

pub fn validate_owner(signed_in: &SignedIn) -> Result<(), DomainError> {
    match signed_in.role {
        MemberRole::Owner => Ok(()),
        MemberRole::Editor => Err(DomainError::Forbidden(OWNER_ONLY.to_string())),
    }
}

fn get_role_name(role: MemberRole) -> &'static str {
    match role {
        MemberRole::Owner => "owner",
        MemberRole::Editor => "editor",
    }
}

pub async fn find_brand_name(state: &AppState, id: Uuid) -> Result<Option<String>, DomainError> {
    let brand = state.marketing.brands.find_brand(id).await?;
    Ok(Some(brand.details.name).filter(|name| !name.is_empty()))
}

async fn find_weekly_person(state: &AppState, id: Uuid) -> Result<Option<Uuid>, DomainError> {
    let Some(service) = state.marketing.posts.service.as_ref() else {
        return Ok(None);
    };
    let weekly = service.posts.find_weekly(id).await?;
    let weekly = weekly.filter(|weekly| weekly.is_on);
    Ok(weekly.map(|weekly| weekly.person_id))
}

async fn load_people_limit(state: &AppState, workspace_id: Uuid) -> Result<i64, DomainError> {
    let credits = state.marketing.credits.as_ref();
    let Some(billing) = credits.and_then(|credits| credits.billing.as_ref()) else {
        return Ok(TRIAL_PEOPLE);
    };
    let first = find_first_brand(state, workspace_id).await?;
    let open = billing.load_open(first).await?;
    Ok(open.map_or(TRIAL_PEOPLE, |open| billing.prices.count_people(open.plan)))
}

#[utoipa::path(get, path = "/api/v1/account/team", tag = "Account",
    responses((status = 200, body = TeamView, description = "The people of this account. Only the owner sees the invites")))]
pub async fn get_team(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<Json<TeamView>> {
    let signed_in = load_signed_in(&headers, &state).await?;
    let id = signed_in.tenant.id;
    let is_owner = signed_in.role == MemberRole::Owner;
    let service = &state.accounts.service;
    let people = service.list_team(id).await?;
    let invites = if is_owner {
        service.list_invites(id).await?
    } else {
        Vec::new()
    };
    let weekly_person = find_weekly_person(&state, id).await?;
    let people = people.into_iter().map(|person| TeamPersonView {
        has_weekly: weekly_person == Some(person.id),
        is_you: person.id == signed_in.person.id,
        id: person.id,
        email: person.email,
        role: get_role_name(person.role).to_string(),
    });
    Ok(Json(TeamView {
        people: people.collect(),
        invites,
        max: load_people_limit(&state, id).await?,
        can_invite: is_owner && state.accounts.can_invite(),
        can_add_guest: is_owner && state.accounts.has_mail,
        guests: state.accounts.guests.list_guests(id).await?,
        yes_rule: load_yes_rule(&state, id).await?,
    }))
}

#[utoipa::path(post, path = "/api/v1/account/team/invites", tag = "Account", request_body = EmailRequest,
    responses((status = 202, description = "The invite is on its way. A second invite replaces the first one"),
              (status = 400, description = "Not an email, or the person is in the team"),
              (status = 402, description = "The plan has no more people"), (status = 403)))]
pub async fn send_invite(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    ValidJson(body): ValidJson<EmailRequest>,
) -> ApiResult<StatusCode> {
    let signed_in = load_signed_in(&headers, &state).await?;
    validate_owner(&signed_in)?;
    if !state.accounts.can_invite() {
        return Err(DomainError::NotConfigured(INVITES_CLOSED.to_string()).into());
    }
    state.accounts.take_try(&headers, &body.email)?;
    let id = signed_in.tenant.id;
    let name = find_brand_name(&state, id).await?;
    let wanted = WantedPerson {
        email: &body.email,
        brand_name: name.as_deref().unwrap_or(A_BRAND),
        max: load_people_limit(&state, id).await?,
    };
    let service = &state.accounts.service;
    service.send_invite((&signed_in.person, id), wanted).await?;
    Ok(StatusCode::ACCEPTED)
}

#[utoipa::path(delete, path = "/api/v1/account/team/invites/{id}", tag = "Account",
    responses((status = 204, description = "The link of this invite does not work now"), (status = 403)))]
pub async fn delete_invite(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let signed_in = load_signed_in(&headers, &state).await?;
    validate_owner(&signed_in)?;
    let service = &state.accounts.service;
    service.delete_invite(signed_in.tenant.id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(delete, path = "/api/v1/account/team/people/{id}", tag = "Account",
    responses((status = 204, description = "The person cannot open the brands of this account now"),
              (status = 403, description = "An editor can remove only the own person"), (status = 404)))]
pub async fn remove_person(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let signed_in = load_signed_in(&headers, &state).await?;
    if id != signed_in.person.id {
        validate_owner(&signed_in)?;
    }
    let workspace_id = signed_in.tenant.id;
    let name = find_brand_name(&state, workspace_id).await?;
    let name = name.as_deref().unwrap_or(A_BRAND);
    let service = &state.accounts.service;
    let person = service.find_team_person(workspace_id, id).await?;
    service.remove_person((workspace_id, name), &person).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(utoipa::OpenApi)]
#[openapi(paths(
    get_team,
    send_invite,
    delete_invite,
    remove_person,
    team_invite::read_invite,
    team_invite::accept_invite,
    team_invite::create_member,
    team_guest::save_guest,
    team_guest::delete_guest
))]
pub struct TeamDoc;
