use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use uuid::Uuid;

use super::super::post_claims::{validate_fresh_price, validate_open_post};
use super::super::post_delivery::save_new_plan;
use super::super::posts::{build_view, find_open_post, PostView};
use super::answers::LATE_POST;
use super::yes::validate_owner;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[utoipa::path(post, path = "/api/v1/posts/{id}/free", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = PostView, description = "The post goes out on its day with no yes"),
              (status = 403, description = "Only the owner plans a post with no yes"),
              (status = 409, description = "The day of the post is over")))]
pub async fn open_held_post(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<PostView>> {
    validate_owner(&member)?;
    let post = find_open_post(&state, &member, id).await?;
    if !post.is_held() {
        return Ok(Json(build_view(&state, post)));
    }
    if post.is_plan_over(Utc::now()) {
        return Err(DomainError::AlreadyExists(LATE_POST.to_string()).into());
    }
    validate_open_post(&post)?;
    validate_fresh_price(&post)?;
    let post = save_new_plan(&state, post.build_free()).await?;
    Ok(Json(build_view(&state, post)))
}
