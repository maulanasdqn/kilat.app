pub mod ads;
pub mod collect;
pub mod products;
pub mod videos;

use std::path::PathBuf;
use std::sync::Arc;

use axum::routing::{get, post};
use axum::Router;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing_port::{MarketingRepository, TechniqueAnalysis, VideoRepository};
use serde::Deserialize;
use uuid::Uuid;

use super::AppState;

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 200;

pub struct MarketingState {
    pub repository: Arc<dyn MarketingRepository>,
    pub videos: Arc<dyn VideoRepository>,
    pub analysis: Option<Arc<dyn TechniqueAnalysis>>,
    pub video_dir: PathBuf,
    pub daily_video_limit: i64,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ListQuery {
    pub limit: Option<i64>,
}

impl ListQuery {
    fn row_limit(&self) -> i64 {
        self.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
    }
}

fn build_not_found(entity: &str, id: Uuid) -> DomainError {
    DomainError::NotFound(format!("{entity} {id}"))
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/products",
            get(products::list_products).post(products::import_products),
        )
        .route("/products/csv", post(products::import_product_csv))
        .route("/products/{id}/history", get(products::list_history))
        .route("/ads", get(ads::list_ads).post(ads::import_ads))
        .route("/ads/csv", post(ads::import_ad_csv))
        .route("/ads/{id}/technique", post(ads::create_technique))
        .route("/techniques", get(ads::list_techniques))
        .route(
            "/videos",
            get(videos::list_videos).post(videos::create_video),
        )
        .route("/videos/{id}", get(videos::get_video))
        .route("/videos/{id}/file", get(videos::get_video_file))
        .route("/collect", post(collect::create_collection))
}
