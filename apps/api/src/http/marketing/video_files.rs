use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::header::{HeaderMap, HeaderValue, CONTENT_DISPOSITION, RANGE};
use axum::http::StatusCode;
use axum::response::Response;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::file_brand::FileBrand;
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::post::Post;
use kilat_core::domain::scene::SceneVideo;
use kilat_core::domain::source_search::format_month;
use kilat_core::domain::video_file::{FileState, VideoFile};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::file_answer::build_object_answer;
use super::plan_end::validate_open_plan;
use super::post_prices::update_price;
use super::post_videos::{build_video_view, load_video, VideoView};
use super::video_words::{save_video, FileWords};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const TOO_MANY: &str = "You made many videos today. You can make the next one tomorrow.";
const TOO_MANY_MONTH: &str =
    "You made many videos this month. You can make the next one next month.";
const FILE_GONE: &str = "This post has no video file yet.";
const VIDEO_TYPE: &str = "video/mp4";

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct FileView {
    pub id: Uuid,
    pub state: FileState,
    pub is_current: bool,
    pub has_file: bool,
    pub problem: Option<String>,
    pub seconds_left: Option<i64>,
    pub can_mail: bool,
    pub words: FileWords,
}

#[derive(Debug, Default, Deserialize, utoipa::IntoParams)]
pub struct FileQuery {
    #[serde(default)]
    pub is_download: bool,
}

pub async fn count_seconds_left(
    state: &AppState,
    file: &VideoFile,
) -> Result<Option<i64>, DomainError> {
    if !file.is_open() {
        return Ok(None);
    }
    let files = &state.marketing.post_videos.files;
    let (usual, before) = tokio::try_join!(
        files.load_usual_seconds(),
        files.count_before(file.asked_at),
    )?;
    Ok(Some(file.count_seconds_left((usual, before), Utc::now())))
}

pub async fn build_file_view(
    state: &AppState,
    member: &WorkspaceMember,
    (post, video): (&Post, &SceneVideo),
) -> Result<Option<FileView>, DomainError> {
    let Some(file) = &video.file else {
        return Ok(None);
    };
    Ok(Some(FileView {
        id: file.id,
        state: file.state,
        is_current: video.is_file_current(),
        has_file: video.has_file(),
        problem: file.problem.clone(),
        seconds_left: count_seconds_left(state, file).await?,
        words: FileWords::build(post, video),
        can_mail: state.accounts.has_mail && member.is_confirmed && member.person_id.is_some(),
    }))
}

async fn load_fresh_post(
    state: &AppState,
    member: &WorkspaceMember,
    post: Post,
) -> Result<Post, DomainError> {
    if !post.is_price_old(Utc::now()) {
        return Ok(post);
    }
    update_price(state, member.build_reader()?, (post, false)).await
}

async fn take_day_slot(state: &AppState, member: &WorkspaceMember) -> Result<(), DomainError> {
    let now = Utc::now();
    let setup = &state.marketing.post_videos;
    let slots = &state.marketing.brand_state.searches;
    let owner = member.workspace_id;
    let month = format!("video-files:{owner}:{}", format_month(now));
    if slots.count_slots(&month).await? >= setup.monthly_files {
        return Err(DomainError::QuotaExceeded(TOO_MANY_MONTH.to_string()));
    }
    let day = format!("video-files:{owner}:{}", now.date_naive());
    if !slots.try_take_slot(&day, setup.daily_files).await? {
        return Err(DomainError::QuotaExceeded(TOO_MANY.to_string()));
    }
    if slots.try_take_slot(&month, setup.monthly_files).await? {
        return Ok(());
    }
    Err(DomainError::QuotaExceeded(TOO_MANY_MONTH.to_string()))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/video/file", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 202, body = VideoView, description = "kilat makes the file"),
              (status = 200, body = VideoView, description = "A sentence needs a check first"),
              (status = 402, description = "The limit of the day")))]
pub async fn start_video_file(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<(StatusCode, Json<VideoView>)> {
    let (post, video) = load_video(&state, &member, id).await?;
    let post = load_fresh_post(&state, &member, post).await?;
    let view = build_video_view(&state, &member, (&post, video)).await?.0;
    if !view.claims.is_empty() {
        return Ok((StatusCode::OK, Json(view)));
    }
    let is_open = view.video.file.as_ref().is_some_and(VideoFile::is_open);
    if is_open || view.video.is_file_current() {
        return Ok((StatusCode::ACCEPTED, Json(view)));
    }
    validate_open_plan(&state, &member).await?;
    let old = view.video.file.as_ref();
    if !old.is_some_and(|file| file.state == FileState::Failed) {
        take_day_slot(&state, &member).await?;
    }
    let setup = &state.marketing.post_videos;
    let owner = member.workspace_id;
    let post = save_video(&state, owner, (post, &view.video)).await?;
    let has_old_price = !post.video.claims.is_empty();
    let brand = state.marketing.brands.find_brand(owner).await?;
    let file = VideoFile::build(&view.video, member.person_id);
    let file = VideoFile {
        key: file.key.filter(|_| !has_old_price),
        brand: FileBrand::build(&brand.details),
        ..file
    };
    setup.files.start_file((owner, id), &file).await?;
    let (post, video) = load_video(&state, &member, id).await?;
    let view = build_video_view(&state, &member, (&post, video)).await?;
    Ok((StatusCode::ACCEPTED, view))
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/video/file", tag = "Posts",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID"), FileQuery),
    responses((status = 200, content_type = "video/mp4"), (status = 206, description = "A part"),
              (status = 404, description = "No file yet")))]
pub async fn read_video_file(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Query(query): Query<FileQuery>,
    headers: HeaderMap,
) -> ApiResult<Response> {
    let setup = &state.marketing.post_videos;
    let video = setup.scenes.find_scenes(member.workspace_id, id).await?;
    let key = video.and_then(|video| video.file).and_then(|file| file.key);
    let missing = || DomainError::NotFound(FILE_GONE.to_string());
    let key = key.ok_or_else(missing)?;
    let object = state.marketing.media.find_object(&key).await?;
    let object = MediaObject {
        content_type: VIDEO_TYPE.to_string(),
        ..object.ok_or_else(missing)?
    };
    let range = headers.get(RANGE).and_then(|value| value.to_str().ok());
    let mut answer = build_object_answer(&object, range)?;
    if query.is_download {
        let name = HeaderValue::from_static("attachment; filename=\"kilat-video.mp4\"");
        answer.headers_mut().insert(CONTENT_DISPOSITION, name);
    }
    Ok(answer)
}
