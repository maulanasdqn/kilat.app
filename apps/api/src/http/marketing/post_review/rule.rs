use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use chrono::Utc;
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_yes::{PlanYes, YesStep};
use serde::Deserialize;
use uuid::Uuid;
use zod_rs::prelude::*;

use super::super::post_delivery::save_new_plan;
use super::yes::{find_owner, validate_owner};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct YesRule {
    pub has_owner_yes: bool,
}

add_body_rules! {
    YesRule => object().field("has_owner_yes", boolean());
}

const YES_FIRST: &str = "The owner says yes before a post goes out. Ask for a yes first.";

pub async fn has_owner_yes(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<bool, DomainError> {
    let brand = state
        .marketing
        .brands
        .find_brand(member.workspace_id)
        .await?;
    Ok(brand.has_owner_yes)
}

pub async fn has_yes_duty(state: &AppState, member: &WorkspaceMember) -> Result<bool, DomainError> {
    match member.role {
        MemberRole::Owner => Ok(false),
        MemberRole::Editor => has_owner_yes(state, member).await,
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
    if member.role == MemberRole::Owner {
        return Ok(post.build_for_owner());
    }
    if has_yes_duty(state, member).await? {
        return Ok(post.build_for_editor(member.person_id));
    }
    Ok(post)
}

pub async fn build_plan_yes(
    state: &AppState,
    member: &WorkspaceMember,
    post: &Post,
) -> Result<Option<PlanYes>, DomainError> {
    if !has_owner_yes(state, member).await? {
        return Ok(None);
    }
    let post = build_for_member(state, member, post.clone()).await?;
    let is_change = post.find_yes_step() == YesStep::Change;
    let old = post.plan.and_then(|plan| plan.yes);
    Ok(match member.role {
        MemberRole::Owner => old,
        MemberRole::Editor => Some(PlanYes {
            changed_by: member.person_id,
            ..old.filter(|_| !is_change).unwrap_or_default()
        }),
    })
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

async fn open_held_posts(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let now = Utc::now();
    let Some(service) = &state.marketing.posts.service else {
        return Ok(());
    };
    for post in service.posts.list_planned(workspace_id).await? {
        if post.is_held() && !post.is_plan_over(now) {
            save_new_plan(state, post.build_free()).await?;
        }
    }
    Ok(())
}

async fn start_asks(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let now = Utc::now();
    let Some(service) = &state.marketing.posts.service else {
        return Ok(());
    };
    let people = state.accounts.service.list_team(workspace_id).await?;
    let owner = find_owner(&people).map(|person| person.id);
    for post in service.posts.list_planned(workspace_id).await? {
        let planner = post.plan.as_ref().and_then(|plan| plan.planned_by);
        let is_free = planner.is_none() || planner == owner || post.is_plan_over(now);
        if !is_free && post.find_yes_step() == YesStep::Free {
            save_new_plan(state, post.build_asked()).await?;
        }
    }
    Ok(())
}

pub async fn start_yes_rule(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let brands = &state.marketing.brands;
    if brands.find_brand(workspace_id).await?.has_owner_yes {
        return Ok(());
    }
    brands.save_yes_rule(workspace_id, true).await?;
    start_asks(state, workspace_id).await
}

#[utoipa::path(put, path = "/api/v1/posts/yes", tag = "Posts", security(("api_key" = [])),
    request_body = YesRule,
    responses((status = 204, description = "The rule is saved. With a yes, the planned posts of the editors wait. With no yes, the posts that wait go out"),
              (status = 403, description = "Only the owner changes this")))]
pub async fn save_yes_rule(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<YesRule>,
) -> ApiResult<StatusCode> {
    validate_owner(&member)?;
    let id = member.workspace_id;
    if body.has_owner_yes {
        start_yes_rule(&state, id).await?;
    } else {
        state.marketing.brands.save_yes_rule(id, false).await?;
        open_held_posts(&state, id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
