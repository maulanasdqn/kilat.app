use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_waiting::{list_waiting_posts, PostTask, WaitingPost};
use serde::Serialize;
use uuid::Uuid;

use super::posts::{build_view, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct WaitingView {
    pub task: PostTask,
    pub post: PostView,
}

pub(super) async fn load_waiting(
    state: &AppState,
    workspace_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Vec<WaitingPost>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let (mut rows, planned) = tokio::try_join!(
        posts.list_posts(workspace_id),
        posts.list_planned(workspace_id),
    )?;
    rows.retain(|post| post.plan.is_none());
    rows.extend(planned.into_iter().filter(|post| post.plan.is_some()));
    let rows = rows.into_iter().map(|post| post.build_current(now));
    Ok(list_waiting_posts(rows.collect(), now))
}

#[utoipa::path(get, path = "/api/v1/posts/waiting", tag = "Posts", security(("api_key" = [])),
    responses((status = 200, body = Vec<WaitingView>, description = "The posts that need the person. The nearest time is first")))]
pub async fn list_waiting(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<WaitingView>>> {
    let rows = load_waiting(&state, member.workspace_id, Utc::now()).await?;
    let views = rows.into_iter().map(|row| WaitingView {
        task: row.task,
        post: build_view(&state, row.post),
    });
    Ok(Json(views.collect()))
}
