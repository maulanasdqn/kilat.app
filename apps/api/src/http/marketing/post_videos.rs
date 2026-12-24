use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{Post, PostClaim};
use kilat_core::domain::post_check::list_open_claims;
use kilat_core::domain::scene::{Scene, SceneVideo, MAX_SCENES};
use kilat_core::domain::scene_port::SceneRepository;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::post_claims::{read_proof, ClaimChoice, ClaimRequest};
use super::post_edits::find_ready_post;
use super::post_source::{load_facts, save_product_image};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const MAKER_CLOSED: &str = "kilat does not make videos yet.";
const POST_OPEN: &str = "Check the sentences of your post first.";
const CLAIM_GONE: &str = "This sentence is not in the video now.";

pub struct VideoSetup {
    pub scenes: Arc<dyn SceneRepository>,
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
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ScenesRequest {
    pub scenes: Vec<Scene>,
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

    fn find_scenes(&self) -> Result<&Arc<dyn SceneRepository>, DomainError> {
        if self.is_open {
            return Ok(&self.scenes);
        }
        Err(DomainError::NotConfigured(MAKER_CLOSED.to_string()))
    }
}

async fn build_video_view(
    state: &AppState,
    member: &WorkspaceMember,
    (post, video): (&Post, SceneVideo),
) -> ApiResult<Json<VideoView>> {
    let facts = load_facts(state, member.build_reader()?, post).await?;
    Ok(Json(VideoView {
        title: post.words.first_line.clone(),
        seconds: video.scenes.iter().map(|scene| scene.seconds).sum(),
        max_scenes: MAX_SCENES,
        claims: list_open_claims(post, &video.build_words(), &facts),
        video,
    }))
}

async fn load_video(
    state: &AppState,
    member: &WorkspaceMember,
    post_id: Uuid,
) -> ApiResult<(Post, SceneVideo)> {
    let scenes = state.marketing.post_videos.find_scenes()?;
    let mut post = find_ready_post(state, member, post_id).await?;
    if let Some(saved) = scenes.find_scenes(member.workspace_id, post_id).await? {
        return Ok((post, saved));
    }
    if post.words.is_empty() || !post.claims.is_empty() {
        return Err(DomainError::InvalidInput(POST_OPEN.to_string()).into());
    }
    if post.product.image_key.is_none() {
        save_product_image(state, &mut post.product).await;
    }
    let video = SceneVideo::build(&post, Utc::now());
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
    responses((status = 200, body = VideoView), (status = 400, description = "A scene is empty")))]
pub async fn save_post_video(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(body): Json<ScenesRequest>,
) -> ApiResult<Json<VideoView>> {
    let (post, video) = load_video(&state, &member, id).await?;
    let changed = video.build_changed(&body.scenes, Utc::now())?;
    let scenes = state.marketing.post_videos.find_scenes()?;
    scenes.save_scenes(member.workspace_id, &changed).await?;
    build_video_view(&state, &member, (&post, changed)).await
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/video/claims", tag = "Posts",
    security(("api_key" = [])), request_body = ClaimRequest,
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = VideoView), (status = 404, description = "No such sentence")))]
pub async fn save_video_claim(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(body): Json<ClaimRequest>,
) -> ApiResult<Json<VideoView>> {
    let (mut post, video) = load_video(&state, &member, id).await?;
    let view = build_video_view(&state, &member, (&post, video)).await?.0;
    let mut claims = view.claims.iter();
    let claim = claims.find(|claim| claim.sentence == body.sentence);
    let claim = claim.ok_or_else(|| DomainError::NotFound(CLAIM_GONE.to_string()))?;
    if body.choice == ClaimChoice::Remove {
        let without = view.video.build_without(&body.sentence);
        let changed = view.video.build_changed(&without.scenes, Utc::now())?;
        let scenes = state.marketing.post_videos.find_scenes()?;
        scenes.save_scenes(member.workspace_id, &changed).await?;
        return build_video_view(&state, &member, (&post, changed)).await;
    }
    if let Some(proof) = read_proof(&body, claim)? {
        post.proofs.push(proof);
        let posts = &state.marketing.posts.find_service()?.posts;
        posts.save_post(&post).await?;
    }
    build_video_view(&state, &member, (&post, view.video)).await
}
