use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_yes::YesStep;
use uuid::Uuid;

use super::super::post_delivery::save_new_delivery;
use super::super::posts::find_open_post;
use super::yes::validate_owner;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

pub const LATE_POST: &str = "This post got no yes in time. Choose a new day first.";
const CHANGED_POST: &str = "This post changed after you opened it. Read it again first.";
const FREE_POST: &str = "This post does not wait for a yes.";
const FIRST_WISH: &str = "A different person asked for a change first.";
const FIRST_YES: &str = "A different person said yes to this post first.";

fn find_stop(member: &WorkspaceMember, post: &Post) -> Option<&'static str> {
    let is_own = post.find_yes_guest() == member.guest_email.as_deref();
    match post.find_yes_step() {
        YesStep::Free => Some(FREE_POST),
        YesStep::Given if is_own => None,
        YesStep::Given => Some(FIRST_YES),
        _ if post.is_plan_over(Utc::now()) => Some(LATE_POST),
        YesStep::Change if !is_own => Some(FIRST_WISH),
        YesStep::Change | YesStep::Waits => None,
    }
}

fn build_stop(text: &str) -> DomainError {
    DomainError::AlreadyExists(text.to_string())
}

pub async fn find_asked_post(
    state: &AppState,
    member: &WorkspaceMember,
    (id, key): (Uuid, Uuid),
) -> ApiResult<Post> {
    validate_owner(member)?;
    let post = find_open_post(state, member, id).await?;
    if post.build_yes_key() != key {
        return Err(build_stop(CHANGED_POST).into());
    }
    match find_stop(member, &post) {
        Some(text) => Err(build_stop(text).into()),
        None => Ok(post),
    }
}

pub async fn save_answer(
    state: &AppState,
    (post, old): (Post, YesStep),
) -> Result<Post, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    if !posts.save_answer(&post, old).await? {
        return Err(build_stop(CHANGED_POST));
    }
    save_new_delivery(state, post).await
}
