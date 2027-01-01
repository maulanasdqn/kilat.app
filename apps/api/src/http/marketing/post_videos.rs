use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostClaim};
use kilat_core::domain::post_check::list_open_claims;
use kilat_core::domain::scene::{Scene, SceneVideo, MAX_SCENES};
use kilat_core::domain::scene_port::{SceneRepository, VideoFileRepository};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::post_checks::find_ready_post;
use super::post_source::{load_facts, save_photos, save_product_image};
use super::video_files::{build_file_view, FileView};
use super::video_words::{save_video, update_video_words};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_name_rule;
use crate::http::body_rules::LIST_LIMIT;
use crate::http::domain_rules::post_rules::build_scene_rules;
use crate::http::error::ApiResult;
use crate::http::AppState;
use zod_rs::prelude::*;

const MAKER_CLOSED: &str = "kilat does not make videos yet.";
const POST_OPEN: &str = "Check the sentences of your post first.";
const OTHER_WINDOW: &str =
    "You changed this video in a different window. This is the newest version.";

pub struct VideoSetup {
    pub scenes: Arc<dyn SceneRepository>,
    pub files: Arc<dyn VideoFileRepository>,
    pub daily_files: i64,
    pub monthly_files: i64,
    pub is_open: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct VideoView {
    #[serde(flatten)]
    pub video: SceneVideo,
    pub title: String,
    pub seconds: usize,
    pub max_scenes: usize,
    pub claims: Vec<PostClaim>,
    pub file: Option<FileView>,
    pub has_old_words: bool,
    pub shop_price: Option<String>,
    pub has_old_price: bool,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ScenesRequest {
    pub scenes: Vec<Scene>,
    #[serde(default)]
    pub known_at: Option<DateTime<Utc>>,
}

add_body_rules! {
    ScenesRequest => object().field("scenes", array(build_scene_rules()).max(LIST_LIMIT)).optional_field("known_at", build_name_rule());
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum VideoMaker {
    Open,
    Closed,
}

impl VideoSetup {
    pub fn find_maker(&self) -> VideoMaker {
        if self.is_open {
            VideoMaker::Open
        } else {
            VideoMaker::Closed
        }
    }

    pub(super) fn find_scenes(&self) -> Result<&Arc<dyn SceneRepository>, DomainError> {
        if self.is_open {
            return Ok(&self.scenes);
        }
        Err(DomainError::NotConfigured(MAKER_CLOSED.to_string()))
    }
}

pub(super) async fn build_video_view(
    state: &AppState,
    member: &WorkspaceMember,
    (post, video): (&Post, SceneVideo),
) -> ApiResult<Json<VideoView>> {
    let facts = load_facts(state, member.build_reader()?, post).await?;
    let mut claims = post.video.claims.clone();
    claims.extend(post.claims.clone());
    let known = Post {
        claims,
        ..post.clone()
    };
    let claims = list_open_claims(&known, &video.build_words(), &facts);
    Ok(Json(VideoView {
        title: post.words.first_line.clone(),
        seconds: video.scenes.iter().map(|scene| scene.seconds).sum(),
        max_scenes: MAX_SCENES,
        has_old_price: claims.is_empty() && !post.video.claims.is_empty(),
        claims,
        has_old_words: video.has_old_words(post),
        shop_price: post.product.format_shown_price(),
        file: build_file_view(state, member, (post, &video)).await?,
        video,
    }))
}

pub(super) async fn load_video(
    state: &AppState,
    member: &WorkspaceMember,
    post_id: Uuid,
) -> ApiResult<(Post, SceneVideo)> {
    let scenes = state.marketing.post_videos.find_scenes()?;
    let post = find_ready_post(state, member, post_id).await?;
    let saved = scenes.find_scenes(member.workspace_id, post_id).await?;
    let Some(saved) = saved else {
        return build_first_video(state, post).await;
    };
    let post = update_video_words(state, member.workspace_id, post).await?;
    Ok((post, saved))
}

pub(super) async fn build_first_video(
    state: &AppState,
    mut post: Post,
) -> ApiResult<(Post, SceneVideo)> {
    if post.words.is_empty() || !post.claims.is_empty() {
        return Err(DomainError::InvalidInput(POST_OPEN.to_string()).into());
    }
    if post.product.image_key.is_none() {
        save_product_image(state, &mut post.product).await;
    }
    let photos = save_photos(state, &post.product).await;
    let video = SceneVideo::build((&post, &photos), Utc::now());
    Ok((post, video))
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/video", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = VideoView, description = "The scenes. This costs no credits"),
              (status = 503, description = "The video maker is closed")))]
pub async fn read_post_video(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<VideoView>> {
    let (post, video) = load_video(&state, &member, id).await?;
    build_video_view(&state, &member, (&post, video)).await
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/video", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = ScenesRequest,
    responses((status = 200, body = VideoView), (status = 400, description = "A scene is empty"),
              (status = 409, description = "The video changed in a different window")))]
pub async fn save_post_video(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ScenesRequest>,
) -> ApiResult<Json<VideoView>> {
    let (post, video) = load_video(&state, &member, id).await?;
    let scenes = state.marketing.post_videos.find_scenes()?;
    if let Some(saved) = scenes.find_scenes(member.workspace_id, id).await? {
        if saved.has_same_scenes(&body.scenes) {
            return build_video_view(&state, &member, (&post, saved)).await;
        }
        if body.known_at.is_some_and(|known| known != saved.updated_at) {
            return Err(DomainError::AlreadyExists(OTHER_WINDOW.to_string()).into());
        }
    }
    let mut changed = video.build_changed(&body.scenes, Utc::now())?;
    changed.post_words = Some(post.words.clone());
    let post = save_video(&state, member.workspace_id, (post, &changed)).await?;
    build_video_view(&state, &member, (&post, changed)).await
}
