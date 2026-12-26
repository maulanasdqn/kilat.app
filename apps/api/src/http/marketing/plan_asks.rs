use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use kilat_core::domain::account::{MemberRole, Person};
use kilat_core::domain::brand_profile::{format_short_text, BrandProfile};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::plan_ask::{AskMail, PlanAsk};
use kilat_core::domain::post::MAX_IDEA;
use kilat_core::domain::post_plan::parse_zone;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::ask_letters::{find_reason, send_ask_mail};
use super::billing::{get_credits, get_service};
use super::post_create::PostRequest;
use super::write_stop::is_credit_empty;
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_name_rule;
use crate::http::body_rules::build_whole_rule;
use crate::http::error::ApiResult;
use crate::http::post_body_rules::add_post_fields;
use crate::http::AppState;
use zod_rs::prelude::*;

const OWNER_ASKS: &str = "You own this workspace. Open the plans to choose one.";
const HAS_CREDITS: &str = "Your workspace has credits. Write your post.";
const MISSING_IDEA: &str = "You did not send an idea to the owner.";
const MAIL_CLOSED: &str = "kilat cannot email the owner now. Send a link in a message.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AskWay {
    Email,
    Link,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct AskRequest {
    pub way: AskWay,
    #[serde(default)]
    pub posts: i64,
    #[serde(flatten)]
    pub request: PostRequest,
}

add_body_rules! {
    AskRequest => add_post_fields(object().field("way", build_name_rule()).optional_field("posts", build_whole_rule()));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AskSide {
    You,
    Team,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct AskView {
    pub owner_email: Option<String>,
    pub can_email: bool,
    pub can_answer: bool,
    pub asked_by: Option<AskSide>,
    pub emailed_at: Option<DateTime<Utc>>,
    pub plans_link: String,
}

struct Asker {
    workspace_id: Uuid,
    person_id: Uuid,
}

fn find_asker(state: &AppState, member: &WorkspaceMember) -> Result<Asker, DomainError> {
    get_service(state)?;
    let is_editor = member.has_plan && member.role == MemberRole::Editor;
    let person_id = member.person_id.filter(|_| is_editor);
    let person_id = person_id.ok_or_else(|| DomainError::InvalidInput(OWNER_ASKS.to_string()))?;
    Ok(Asker {
        workspace_id: member.workspace_id,
        person_id,
    })
}

fn find_day(brand: &BrandProfile, now: DateTime<Utc>) -> Result<NaiveDate, DomainError> {
    let zone = brand.time_zone.as_deref().map(parse_zone).transpose()?;
    Ok(now.with_timezone(&zone.unwrap_or_default()).date_naive())
}

pub fn can_read(owner: &Person) -> bool {
    owner.is_confirmed() && !owner.is_unopened
}

async fn list_owners(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<(Vec<Person>, bool), DomainError> {
    let mut owners = state.accounts.mails.list_owners(workspace_id).await?;
    owners.sort_by_key(|person| person.is_unopened);
    let has_reader = owners.iter().any(can_read);
    Ok((owners, has_reader && state.accounts.has_mail))
}

async fn load_view(state: &AppState, member: &WorkspaceMember) -> Result<AskView, DomainError> {
    let asker = find_asker(state, member)?;
    let credits = get_credits(state)?;
    let plan = credits.load_view(asker.workspace_id).await?;
    let plans_path = find_reason(&plan).get_plans_path();
    let asks = &credits.asks;
    let brand = state.marketing.brands.find_brand(asker.workspace_id);
    let today = find_day(&brand.await?, Utc::now())?;
    let mail = asks.find_mail(asker.workspace_id).await?;
    let mail = mail.filter(|mail| mail.day == today);
    let own = asks.find_ask(asker.workspace_id, asker.person_id).await?;
    let (owners, can_email) = list_owners(state, asker.workspace_id).await?;
    let asked_by = mail.as_ref().and_then(|mail| {
        if mail.person_id == asker.person_id {
            return Some(AskSide::You);
        }
        let own = own.filter(|ask| ask.asked_at >= mail.sent_at);
        own.map(|_| AskSide::Team)
    });
    Ok(AskView {
        owner_email: owners.into_iter().next().map(|person| person.email),
        can_email,
        can_answer: state.accounts.has_mail && member.is_confirmed,
        asked_by,
        emailed_at: mail.map(|mail| mail.sent_at),
        plans_link: state.accounts.service.build_page_link(plans_path),
    })
}

#[utoipa::path(get, path = "/api/v1/credits/ask", tag = "Plans", security(("api_key" = [])),
    responses((status = 200, body = AskView), (status = 400, description = "The owner asks nobody")))]
pub async fn get_ask(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<AskView>> {
    Ok(Json(load_view(&state, &member).await?))
}

async fn send_ask(
    state: &AppState,
    member: &WorkspaceMember,
    (ask, body): (&PlanAsk, &PostRequest),
) -> Result<(), DomainError> {
    let (owners, can_email) = list_owners(state, ask.workspace_id).await?;
    if !can_email {
        return Err(DomainError::NotConfigured(MAIL_CLOSED.to_string()));
    }
    let brand = state.marketing.brands.find_brand(ask.workspace_id).await?;
    let asks = &get_credits(state)?.asks;
    let mail = AskMail {
        person_id: ask.person_id,
        day: find_day(&brand, ask.asked_at)?,
        sent_at: ask.asked_at,
    };
    if !asks.try_take_mail(ask.workspace_id, &mail).await? {
        return Ok(());
    }
    let sent = send_ask_mail(state, (member, ask), (body, &owners)).await;
    if sent.is_err() {
        asks.delete_mail(ask.workspace_id).await?;
    }
    sent
}

#[utoipa::path(post, path = "/api/v1/credits/ask", tag = "Plans", security(("api_key" = [])),
    request_body = AskRequest,
    responses((status = 200, body = AskView),
              (status = 400, description = "The workspace has credits, or the person is the owner")))]
pub async fn save_ask(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<AskRequest>,
) -> ApiResult<Json<AskView>> {
    let asker = find_asker(&state, &member)?;
    let credits = get_credits(&state)?;
    let plan = credits.load_view(asker.workspace_id).await?;
    if !is_credit_empty(&plan) && plan.posts_left >= body.posts {
        return Err(DomainError::InvalidInput(HAS_CREDITS.to_string()).into());
    }
    let idea = format_short_text(body.request.idea.as_deref().unwrap_or_default(), MAX_IDEA);
    let ask = PlanAsk {
        workspace_id: asker.workspace_id,
        person_id: asker.person_id,
        asked_at: Utc::now(),
        idea: (!idea.is_empty()).then_some(idea),
        request: serde_json::to_value(&body.request).unwrap_or_default(),
        is_open: is_credit_empty(&plan),
    };
    let old = credits
        .asks
        .find_ask(ask.workspace_id, ask.person_id)
        .await?;
    let ask = ask.join_old(old);
    if body.way == AskWay::Email {
        send_ask(&state, &member, (&ask, &body.request)).await?;
    }
    credits.asks.save_ask(&ask).await?;
    Ok(Json(load_view(&state, &member).await?))
}

#[utoipa::path(get, path = "/api/v1/credits/ask/idea", tag = "Plans", security(("api_key" = [])),
    responses((status = 200, body = PostRequest), (status = 404, description = "No idea is saved")))]
pub async fn get_asked_idea(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<PostRequest>> {
    let missing = || DomainError::NotFound(MISSING_IDEA.to_string());
    let person_id = member.person_id.ok_or_else(missing)?;
    let asks = &get_credits(&state)?.asks;
    let ask = asks.find_ask(member.workspace_id, person_id).await?;
    let request = ask.and_then(|ask| serde_json::from_value(ask.request).ok());
    Ok(Json(request.ok_or_else(missing)?))
}
