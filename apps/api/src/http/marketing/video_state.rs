use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use uuid::Uuid;

use super::video_files::{build_file_view, FileView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[utoipa::path(get, path = "/api/v1/posts/{id}/video/state", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = Option<FileView>)))]
pub async fn find_video_state(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Option<FileView>>> {
    let scenes = &state.marketing.post_videos.scenes;
    let video = scenes.find_scenes(member.workspace_id, id).await?;
    let view = match &video {
        Some(video) => build_file_view(&state, &member, video).await?,
        None => None,
    };
    Ok(Json(view))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/video/seen", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 204)))]
pub async fn save_video_seen(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let files = &state.marketing.post_videos.files;
    files.save_seen(member.workspace_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
