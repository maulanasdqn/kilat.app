use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use chrono::Utc;
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_yes::{PlanYes, YesStep};
use kilat_core::domain::team::find_owner;
use kilat_core::domain::yes_rule::YesRule;
use serde::Deserialize;
use uuid::Uuid;
use zod_rs::prelude::*;

use super::super::post_delivery::save_new_plan;
use super::yes::validate_owner;
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_name_rule;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct RuleRequest {
    pub rule: YesRule,
}

add_body_rules! {
    RuleRequest => object().field("rule", build_name_rule());
}

const YES_FIRST: &str = "This post needs a yes before it goes out. Ask for a yes first.";
const GUEST_FIRST: &str = "Add a person who says yes by email first.";

pub async fn find_open_rule(
    state: &AppState,
    (workspace_id, rule): (Uuid, YesRule),
) -> Result<YesRule, DomainError> {
    if rule != YesRule::Guest {
        return Ok(rule);
    }
    let guests = state.accounts.guests.list_guests(workspace_id).await?;
    let has_reader = guests.iter().any(|guest| !guest.is_stopped);
    Ok(if has_reader { rule } else { YesRule::Team })
}

pub async fn load_yes_rule(state: &AppState, workspace_id: Uuid) -> Result<YesRule, DomainError> {
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    find_open_rule(state, (workspace_id, brand.yes_rule)).await
}

pub async fn has_yes_duty(state: &AppState, member: &WorkspaceMember) -> Result<bool, DomainError> {
    let rule = load_yes_rule(state, member.workspace_id).await?;
    Ok(rule.has_duty(member.role))
}

fn build_by_rule(post: Post, member: &WorkspaceMember, rule: YesRule) -> Post {
    match (member.role, rule) {
        (MemberRole::Owner, YesRule::Guest) => post.build_with_changer(member.person_id),
        (MemberRole::Owner, _) => post.build_for_owner(),
        (MemberRole::Editor, YesRule::Nobody) => post,
        (MemberRole::Editor, _) => post.build_for_editor(member.person_id),
    }
}

pub async fn build_for_member(
    state: &AppState,
    member: &WorkspaceMember,
    post: Post,
) -> Result<Post, DomainError> {
    if post.plan.is_none() {
        return Ok(post);
    }
    let rule = load_yes_rule(state, member.workspace_id).await?;
    Ok(build_by_rule(post, member, rule))
}

pub async fn build_plan_yes(
    state: &AppState,
    member: &WorkspaceMember,
    post: &Post,
) -> Result<Option<PlanYes>, DomainError> {
    let rule = load_yes_rule(state, member.workspace_id).await?;
    if rule == YesRule::Nobody {
        return Ok(None);
    }
    let post = build_by_rule(post.clone(), member, rule);
    let is_change = post.find_yes_step() == YesStep::Change;
    let had_plan = post.plan.is_some();
    let old = post.plan.and_then(|plan| plan.yes);
    let is_open = member.role == MemberRole::Owner && had_plan && old.is_none();
    if is_open || !rule.has_duty(member.role) {
        return Ok(old);
    }
    Ok(Some(PlanYes {
        changed_by: member.person_id,
        ..old.filter(|_| !is_change).unwrap_or_default()
    }))
}

pub async fn validate_send(
    state: &AppState,
    member: &WorkspaceMember,
    post: &Post,
) -> Result<(), DomainError> {
    post.validate_yes()?;
    if post.plan.is_none() && has_yes_duty(state, member).await? {
        return Err(DomainError::AlreadyExists(YES_FIRST.to_string()));
    }
    Ok(())
}

async fn find_owner_id(state: &AppState, workspace_id: Uuid) -> Result<Option<Uuid>, DomainError> {
    let people = state.accounts.service.list_team(workspace_id).await?;
    Ok(find_owner(&people).map(|person| person.id))
}

fn is_made_by(post: &Post, owner: Option<Uuid>) -> bool {
    let maker = post.find_maker_id();
    maker.is_none() || maker == owner
}

async fn update_plans(
    state: &AppState,
    workspace_id: Uuid,
    build: impl Fn(Post) -> Option<Post>,
) -> Result<(), DomainError> {
    let now = Utc::now();
    let Some(service) = &state.marketing.posts.service else {
        return Ok(());
    };
    for post in service.posts.list_planned(workspace_id).await? {
        if post.is_plan_over(now) {
            continue;
        }
        if let Some(post) = build(post) {
            save_new_plan(state, post).await?;
        }
    }
    Ok(())
}

pub async fn start_yes_rule(
    state: &AppState,
    (workspace_id, rule): (Uuid, YesRule),
) -> Result<(), DomainError> {
    let brands = &state.marketing.brands;
    let old = brands.find_brand(workspace_id).await?.yes_rule;
    if old == rule {
        return Ok(());
    }
    brands.save_yes_rule(workspace_id, rule).await?;
    let owner = find_owner_id(state, workspace_id).await?;
    let build = |post: Post| {
        let maker = if is_made_by(&post, owner) {
            MemberRole::Owner
        } else {
            MemberRole::Editor
        };
        match (rule.has_duty(maker), post.find_yes_step()) {
            (true, YesStep::Free) => Some(post.build_asked()),
            (false, YesStep::Waits | YesStep::Change) => Some(post.build_free()),
            _ => None,
        }
    };
    update_plans(state, workspace_id, build).await
}

#[utoipa::path(put, path = "/api/v1/posts/yes", tag = "Posts", security(("api_key" = [])),
    request_body = RuleRequest,
    responses((status = 204, description = "The rule is saved. The planned posts that need a yes now wait, and the others go out on their day"),
              (status = 400, description = "No person says yes by email"),
              (status = 403, description = "Only the owner changes this")))]
pub async fn save_yes_rule(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<RuleRequest>,
) -> ApiResult<StatusCode> {
    validate_owner(&member)?;
    let id = member.workspace_id;
    if find_open_rule(&state, (id, body.rule)).await? != body.rule {
        return Err(DomainError::InvalidInput(GUEST_FIRST.to_string()).into());
    }
    start_yes_rule(&state, (id, body.rule)).await?;
    Ok(StatusCode::NO_CONTENT)
}
