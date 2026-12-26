use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_video::VideoWords;
use kilat_core::domain::scene::SceneVideo;
use serde::Serialize;
use uuid::Uuid;

use super::post_claims::{read_proof, ClaimChoice, ClaimRequest};
use super::post_videos::{build_first_video, build_video_view, load_video, VideoView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const CLAIM_GONE: &str = "This sentence is not in the video now.";

#[derive(Debug, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileWords {
    Same,
    Old,
}

impl FileWords {
    pub fn build(post: &Post, video: &SceneVideo) -> Self {
        if video.has_old_words(post) || !video.is_file_current() {
            Self::Old
        } else {
            Self::Same
        }
    }
}

pub async fn update_video_words(
    state: &AppState,
    workspace_id: Uuid,
    post: Post,
) -> Result<Post, DomainError> {
    let scenes = &state.marketing.post_videos.scenes;
    let video = scenes.find_scenes(workspace_id, post.id).await?;
    let words = video.map_or_else(VideoWords::default, |video| {
        post.video.build_current(&video)
    });
    if words == post.video {
        return Ok(post);
    }
    let known = Post {
        video: words,
        ..post
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&known).await?;
    Ok(known)
}

pub async fn save_video(
    state: &AppState,
    workspace_id: Uuid,
    (post, video): (Post, &SceneVideo),
) -> Result<Post, DomainError> {
    let scenes = state.marketing.post_videos.find_scenes()?;
    scenes.save_scenes(workspace_id, video).await?;
    update_video_words(state, workspace_id, post).await
}

async fn save_video_proof(
    state: &AppState,
    post: Post,
    (body, view): (&ClaimRequest, &VideoView),
) -> ApiResult<Post> {
    let mut claims = view.claims.iter();
    let claim = claims.find(|claim| claim.sentence == body.sentence);
    let claim = claim.ok_or_else(|| DomainError::NotFound(CLAIM_GONE.to_string()))?;
    let Some(proof) = read_proof(body, claim)? else {
        return Ok(post);
    };
    let mut known = post;
    if claim.price.is_some() {
        known.product.price_read_at = Some(Utc::now());
    }
    known.proofs.push(proof);
    known.video = known.video.build_proven(&known.proofs);
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&known).await?;
    Ok(known)
}

fn find_new_words(body: &ClaimRequest, view: &VideoView) -> Option<String> {
    let mut claims = view.claims.iter();
    let claim = claims.find(|claim| claim.sentence == body.sentence);
    match body.choice {
        ClaimChoice::Remove => Some(String::new()),
        ClaimChoice::True => claim.and_then(|claim| claim.true_sentence.clone()),
        ClaimChoice::Proof | ClaimChoice::Yes => None,
    }
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/video/claims", tag = "Posts",
    security(("api_key" = [])), request_body = ClaimRequest,
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = VideoView), (status = 404, description = "No such sentence")))]
pub async fn save_video_claim(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ClaimRequest>,
) -> ApiResult<Json<VideoView>> {
    let (post, video) = load_video(&state, &member, id).await?;
    let view = build_video_view(&state, &member, (&post, video)).await?.0;
    let post = save_video_proof(&state, post, (&body, &view)).await?;
    let Some(new) = find_new_words(&body, &view) else {
        return build_video_view(&state, &member, (&post, view.video)).await;
    };
    let replaced = view.video.build_replaced(&body.sentence, &new);
    let changed = view.video.build_changed(&replaced.scenes, Utc::now())?;
    let post = save_video(&state, member.workspace_id, (post, &changed)).await?;
    build_video_view(&state, &member, (&post, changed)).await
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/video/words", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = VideoView, description = "The scenes have the words of the post now"),
              (status = 400, description = "A sentence of the post needs a check")))]
pub async fn load_post_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<VideoView>> {
    let (post, old) = load_video(&state, &member, id).await?;
    let (post, new) = build_first_video(&state, post).await?;
    let video = SceneVideo {
        file: old.file,
        ..new
    };
    let post = save_video(&state, member.workspace_id, (post, &video)).await?;
    build_video_view(&state, &member, (&post, video)).await
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/video/words", tag = "Posts",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = VideoView, description = "The scenes stay the same until the post changes again")))]
pub async fn save_own_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<VideoView>> {
    let (post, saved) = load_video(&state, &member, id).await?;
    let video = SceneVideo {
        post_words: Some(post.words.clone()),
        ..saved
    };
    let post = save_video(&state, member.workspace_id, (post, &video)).await?;
    build_video_view(&state, &member, (&post, video)).await
}
