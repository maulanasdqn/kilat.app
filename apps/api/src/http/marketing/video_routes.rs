use std::sync::Arc;

use axum::routing::{get, post};
use axum::Router;

use super::{post_videos, video_files, video_looks, video_news, video_state, video_words};
use crate::http::AppState;

pub fn build_video_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/posts/{id}/video",
            get(post_videos::read_post_video).put(post_videos::save_post_video),
        )
        .route(
            "/posts/{id}/video/claims",
            post(video_words::save_video_claim),
        )
        .route(
            "/posts/{id}/video/file",
            get(video_files::read_video_file).post(video_files::start_video_file),
        )
        .route(
            "/posts/{id}/video/words",
            post(video_words::load_post_words).put(video_words::save_own_words),
        )
        .route(
            "/posts/{id}/video/looks",
            post(video_looks::build_video_looks),
        )
        .route("/posts/{id}/video/seen", post(video_state::save_video_seen))
        .route(
            "/posts/{id}/video/state",
            get(video_state::find_video_state),
        )
        .route("/posts/videos", get(video_news::list_video_news))
}
