use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::header::{HeaderMap, HeaderValue, CONTENT_DISPOSITION, RANGE};
use axum::response::Response;
use kilat_core::domain::error::DomainError;
use uuid::Uuid;

use super::file_answer::build_object_answer;
use super::posts::find_open_post;
use super::video_files::FileQuery;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const FILE_GONE: &str = "This post does not have this file.";

#[utoipa::path(get, path = "/api/v1/posts/{id}/files/{place}", tag = "Posts",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID"),
           ("place" = usize, Path, description = "The place of the file, from 0"), FileQuery),
    responses((status = 200, description = "A picture or a clip of a moved post"),
              (status = 206, description = "A part"), (status = 404, description = "Not found")))]
pub async fn read_moved_file(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, place)): Path<(Uuid, usize)>,
    Query(query): Query<FileQuery>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let post = find_open_post(&state, &member, id).await?;
    let missing = || DomainError::NotFound(FILE_GONE.to_string());
    let files = post.moved.map(|work| work.files).unwrap_or_default();
    let file = files.into_iter().nth(place).ok_or_else(missing)?;
    let object = state.marketing.media.find_object(&file.key).await?;
    let range = headers.get(RANGE).and_then(|value| value.to_str().ok());
    let mut answer = build_object_answer(&object.ok_or_else(missing)?, range)?;
    if query.is_download {
        let line = format!("attachment; filename=\"kilat-{}-{}\"", place + 1, file.name);
        let line = HeaderValue::from_str(&line).map_err(|err| DomainError::Internal(err.into()))?;
        answer.headers_mut().insert(CONTENT_DISPOSITION, line);
    }
    Ok(answer)
}
