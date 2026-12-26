use crate::http::valid_json::ValidJson;
use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::file_brand::FileBrand;
use kilat_core::domain::scene::Scene;
use kilat_core::infrastructure::picture_size::{read_picture_shape, PictureShape};
use kilat_video::look_plan::{build_looks, SceneRow};
use kilat_video::scene_cover::find_shade_top;
use kilat_video::scene_look::{Anchor, Cover, PhotoBox, SceneLook, TextRow};
use kilat_video::scene_maker::PICTURE_GONE;
use kilat_video::scene_renderer::PICTURE_PROBLEM;
use serde::Serialize;
use uuid::Uuid;

use super::post_videos::{load_video, ScenesRequest};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Debug, Clone, Copy, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RowPlace {
    BottomLeft,
    BottomRight,
    MiddleLeft,
    MiddleRight,
    TopCenter,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LookRow {
    pub lines: Vec<String>,
    pub size: u32,
    pub weight: u32,
    pub place: RowPlace,
    pub left: u32,
    pub top: u32,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LookPhoto {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
    pub has_motion: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LookView {
    pub seconds: usize,
    pub image_key: Option<String>,
    pub back: String,
    pub paint: String,
    pub photo: Option<LookPhoto>,
    pub shade_top: Option<u32>,
    pub rows: Vec<LookRow>,
}

impl From<TextRow> for LookRow {
    fn from(row: TextRow) -> Self {
        let place = match row.anchor {
            Anchor::BottomLeft => RowPlace::BottomLeft,
            Anchor::BottomRight => RowPlace::BottomRight,
            Anchor::MiddleLeft => RowPlace::MiddleLeft,
            Anchor::MiddleRight => RowPlace::MiddleRight,
            Anchor::TopCenter => RowPlace::TopCenter,
        };
        Self {
            lines: row.block.lines,
            size: row.block.size,
            weight: row.weight,
            place,
            left: row.place.0,
            top: row.place.1,
        }
    }
}

impl From<PhotoBox> for LookPhoto {
    fn from(photo: PhotoBox) -> Self {
        Self {
            left: photo.place.0,
            top: photo.place.1,
            width: photo.size.0,
            height: photo.size.1,
            has_motion: photo.has_motion,
        }
    }
}

fn build_view((scene, look): (Scene, SceneLook)) -> LookView {
    let shade_top = match look.cover {
        Some(Cover::Shade { words_top }) => Some(find_shade_top(words_top)),
        _ => None,
    };
    LookView {
        seconds: scene.seconds,
        image_key: scene.image_key,
        back: look.back.format_css(),
        paint: look.paint.format_css(),
        photo: look.photo.map(LookPhoto::from),
        shade_top,
        rows: look.rows.into_iter().map(LookRow::from).collect(),
    }
}

async fn load_shape(state: &AppState, key: &str) -> Result<PictureShape, DomainError> {
    let refuse = |text: &str| DomainError::InvalidInput(text.to_string());
    let object = state.marketing.media.find_object(key).await?;
    let bytes = object.ok_or_else(|| refuse(PICTURE_GONE))?.bytes;
    let shape = tokio::task::spawn_blocking(move || read_picture_shape(&bytes)).await;
    let shape = shape.map_err(|error| DomainError::Internal(error.into()))?;
    shape.ok_or_else(|| refuse(PICTURE_PROBLEM))
}

async fn load_shapes(
    state: &AppState,
    scenes: &[Scene],
) -> Result<HashMap<String, PictureShape>, DomainError> {
    let mut shapes = HashMap::new();
    for key in scenes.iter().filter_map(|scene| scene.image_key.as_ref()) {
        if !shapes.contains_key(key) {
            shapes.insert(key.clone(), load_shape(state, key).await?);
        }
    }
    Ok(shapes)
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/video/looks", tag = "Posts",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = ScenesRequest,
    responses((status = 200, body = Vec<LookView>, description = "The look of each scene in the file. This saves nothing"),
              (status = 400, description = "A scene is empty")))]
pub async fn build_video_looks(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ScenesRequest>,
) -> ApiResult<Json<Vec<LookView>>> {
    let (_, video) = load_video(&state, &member, id).await?;
    let scenes = video.build_changed(&body.scenes, Utc::now())?.scenes;
    let shapes = load_shapes(&state, &scenes).await?;
    let brands = &state.marketing.brands;
    let brand = brands.find_brand(member.workspace_id).await?;
    let rows = scenes.iter().map(|scene| SceneRow {
        words: &scene.words,
        image_key: scene.image_key.as_deref(),
        shape: scene
            .image_key
            .as_ref()
            .and_then(|key| shapes.get(key))
            .copied(),
    });
    let brand = FileBrand::build(&brand.details);
    let looks = build_looks(&rows.collect::<Vec<_>>(), brand.as_ref());
    let views = scenes.into_iter().zip(looks).map(build_view);
    Ok(Json(views.collect()))
}
