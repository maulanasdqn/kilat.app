use kilat_core::domain::account::MemberRole;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_yes::{PlanYes, YesStep};

use crate::http::access::WorkspaceMember;
use crate::http::AppState;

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
        return Ok(post.build_for_editor());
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
        MemberRole::Editor => Some(old.filter(|_| !is_change).unwrap_or_default()),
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
