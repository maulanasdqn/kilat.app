use std::sync::Arc;
use std::time::Duration;

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::application::video_mail::VideoLetter;
use kilat_core::domain::account::Person;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::{build_picture_link, PictureSize};
use kilat_core::domain::video_file::{find_tell_time, FileState, OwnedFile};
use serde::Serialize;
use uuid::Uuid;

use super::video_files::count_seconds_left;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const TURN_TIME: Duration = Duration::from_secs(15);

#[derive(Serialize, utoipa::ToSchema)]
pub struct VideoNews {
    pub post_id: Uuid,
    pub name: String,
    pub image_key: Option<String>,
    pub state: FileState,
    pub seconds_left: Option<i64>,
}

#[utoipa::path(get, path = "/api/v1/posts/videos", tag = "Posts", security(("api_key" = [])),
    responses((status = 200, body = Vec<VideoNews>,
        description = "The videos that kilat makes now, and the videos that nobody opened yet")))]
pub async fn list_video_news(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<VideoNews>>> {
    let setup = &state.marketing.post_videos;
    if !setup.is_open {
        return Ok(Json(Vec::new()));
    }
    let posts = &state.marketing.posts.find_service()?.posts;
    let mut news = Vec::new();
    for owned in setup.files.list_news(member.workspace_id).await? {
        let found = posts.find_post(member.workspace_id, owned.post_id).await?;
        let Some(post) = found else {
            continue;
        };
        let mut scenes = owned.file.scenes.iter();
        news.push(VideoNews {
            post_id: owned.post_id,
            name: post.format_name(),
            image_key: scenes.find_map(|scene| scene.image_key.clone()),
            state: owned.file.state,
            seconds_left: count_seconds_left(&state, &owned.file).await?,
        });
    }
    news.sort_by_key(|row| row.state != FileState::Ready);
    Ok(Json(news))
}

async fn send_video_mail(state: &AppState, owned: &OwnedFile) -> Result<(), DomainError> {
    let file = &owned.file;
    let Some(person_id) = file.person_id.filter(|_| !file.is_seen) else {
        return Ok(());
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    let post = posts.find_post(owned.workspace_id, owned.post_id).await?;
    let person = state.accounts.mails.find_mail_person(person_id).await?;
    let person = person.filter(Person::is_confirmed);
    let (Some(post), Some(person)) = (post, person) else {
        return Ok(());
    };
    let own = state.accounts.brands.list_own_brands(person_id).await?;
    if !own.contains(&owned.workspace_id) {
        return Ok(());
    }
    let brand = state.marketing.brands.find_brand(owned.workspace_id);
    let path = format!("/create/posts/{}/video/file", owned.post_id);
    let image_key = file.scenes.iter().find_map(|scene| scene.image_key.clone());
    let site_url = state.accounts.service.build_page_link("");
    let letter = VideoLetter {
        to: person.email,
        brand: brand.await?.details.name,
        name: post.format_name(),
        link: state.accounts.service.build_page_link(&path),
        picture: build_picture_link(&site_url, image_key.as_deref(), PictureSize::Small),
    };
    let is_ready = file.state == FileState::Ready;
    state
        .accounts
        .service
        .send_mail(&letter.build_mail(is_ready))
        .await
}

pub async fn send_video_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let files = &state.marketing.post_videos.files;
    for owned in files.take_untold(find_tell_time(now)).await? {
        if let Err(error) = send_video_mail(state, &owned).await {
            tracing::error!(id = %owned.post_id, %error, "An email about a video was not sent.");
        }
    }
    Ok(())
}

pub async fn run_video_mails(state: &AppState) {
    if !state.accounts.has_mail || !state.marketing.post_videos.is_open {
        return;
    }
    let mut timer = tokio::time::interval(TURN_TIME);
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = send_video_mails(state, Utc::now()).await {
            tracing::error!(%error, "The emails about videos did not start.");
        }
    }
}
