use std::sync::Arc;

use axum::routing::{get, post, put};
use axum::Router;

use super::{card_files, carousel_cards, carousels};
use crate::http::AppState;

#[path = "articles.rs"]
pub mod articles;
#[path = "carousel_checks.rs"]
pub mod carousel_checks;
#[path = "carousel_copies.rs"]
pub mod carousel_copies;

pub fn build_carousel_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/posts/{id}/article", put(articles::save_article))
        .route(
            "/posts/{id}/article/copy",
            get(articles::find_article_copy).post(articles::create_article_copy),
        )
        .route(
            "/posts/{id}/carousel",
            post(carousels::create_carousel).put(carousel_cards::save_cards),
        )
        .route(
            "/posts/{id}/carousel/look",
            post(carousels::create_new_look),
        )
        .route(
            "/posts/{id}/carousel/use",
            put(carousels::save_carousel_use),
        )
        .route(
            "/posts/{id}/carousel/preview",
            get(card_files::read_card_preview),
        )
        .route(
            "/posts/{id}/carousel/copy",
            get(carousel_copies::find_carousel_copy).post(carousel_copies::create_carousel_copy),
        )
        .route(
            "/posts/{id}/carousel/{place}",
            get(card_files::read_card_file),
        )
}
