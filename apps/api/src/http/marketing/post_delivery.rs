use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::post_plan::PostPlan;
use uuid::Uuid;

use super::due_letters::send_stopped_mail;
use super::post_checks::find_ready_post;
use super::posts::{build_view, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const IS_SENDING: &str = "kilat sends this post to WordPress now. Try again in a minute.";
const LOST_LOGIN: &str = "Log in to WordPress first.";
const MISSING_PROBLEM: &str = "This post does not wait for WordPress.";

pub fn validate_rest(post: &Post) -> Result<(), DomainError> {
    if post.is_being_sent(Utc::now()) {
        return Err(DomainError::AlreadyExists(IS_SENDING.to_string()));
    }
    Ok(())
}

pub async fn list_auto_places(
    state: &AppState,
    (workspace_id, post): (Uuid, &Post),
    places: &[PostPlace],
) -> Result<Vec<PostPlace>, DomainError> {
    if post.moved.is_some() || !places.contains(&PostPlace::Wordpress) {
        return Ok(Vec::new());
    }
    let link = state.marketing.blog.find_link(workspace_id).await?;
    let link = link.filter(|link| !link.is_lost);
    Ok(link.map(|_| PostPlace::Wordpress).into_iter().collect())
}

pub async fn save_new_delivery(state: &AppState, mut post: Post) -> Result<Post, DomainError> {
    if let (Some(service), Some(old)) = (&state.marketing.blog.service, &post.delivery) {
        let new = old.build_new();
        service.parts.posts.save_delivery(post.id, &new).await?;
        post.delivery = Some(new);
    }
    Ok(post)
}

pub async fn save_new_plan(state: &AppState, post: Post) -> Result<Post, DomainError> {
    let post = save_new_delivery(state, post).await?;
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&post).await?;
    Ok(post)
}

async fn find_stopped_post(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<(Post, PostPlan)> {
    let post = find_ready_post(state, member, id).await?;
    validate_rest(&post)?;
    let plan = post.plan.clone().filter(|_| post.has_auto_place());
    let plan = plan.ok_or_else(|| DomainError::NotFound(MISSING_PROBLEM.to_string()))?;
    Ok((post, plan))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/delivery", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "kilat sends the post again in less than a minute"),
              (status = 409, description = "kilat needs a new login, or sends the post now")))]
pub async fn start_delivery(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    let (post, plan) = find_stopped_post(&state, &member, id).await?;
    post.validate_yes()?;
    let owned = (member.workspace_id, &post);
    let places = list_auto_places(&state, owned, &plan.places).await?;
    if places.is_empty() {
        return Err(DomainError::AlreadyExists(LOST_LOGIN.to_string()).into());
    }
    let goes_out_at = Utc::now();
    let plan = PostPlan {
        goes_out_at,
        ..plan
    };
    let post = save_new_plan(&state, post.build_planned(plan)).await?;
    Ok(Json(build_view(&state, post)))
}

#[utoipa::path(delete, path = "/api/v1/posts/{id}/delivery", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "The person posts it by hand. The plan stays")))]
pub async fn stop_delivery(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    let (post, plan) = find_stopped_post(&state, &member, id).await?;
    let plan = Some(PostPlan {
        auto_places: Vec::new(),
        ..plan
    });
    let post = save_new_plan(&state, Post { plan, ..post }).await?;
    Ok(Json(build_view(&state, post)))
}

pub async fn send_blog_posts(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let Some(service) = &state.marketing.blog.service else {
        return Ok(());
    };
    for owned in service.send_due_posts(now).await? {
        if let Err(error) = send_stopped_mail(state, (&owned, now)).await {
            tracing::error!(id = %owned.post.id, %error, "The email about a stopped post was not sent.");
        }
    }
    Ok(())
}
