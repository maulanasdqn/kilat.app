use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostState};
use uuid::Uuid;

use super::post_review::rule::build_for_member;
use super::posts::find_open_post;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const STILL_WRITING: &str = "kilat writes this post now. Wait until the words are ready.";
const FIXED_WORDS: &str = "kilat cannot change this type of post yet. You can copy the words.";
const MOVED_WORDS: &str = "kilat did not write this post. Tap the words to change them yourself.";

pub async fn find_ready_post(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<Post> {
    let post = find_open_post(state, member, id).await?;
    if post.state == PostState::Writing {
        return Err(DomainError::AlreadyExists(STILL_WRITING.to_string()).into());
    }
    Ok(build_for_member(state, member, post).await?)
}

pub async fn find_editable_post(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<Post> {
    let post = find_ready_post(state, member, id).await?;
    if post.is_fixed() {
        return Err(DomainError::AlreadyExists(FIXED_WORDS.to_string()).into());
    }
    Ok(post)
}

pub async fn find_own_post(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<Post> {
    let post = find_ready_post(state, member, id).await?;
    if post.moved.is_some() {
        return Err(DomainError::AlreadyExists(MOVED_WORDS.to_string()).into());
    }
    Ok(post)
}
