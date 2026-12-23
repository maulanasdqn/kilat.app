pub mod ad_explorer;
pub mod ads;
pub mod collect;
pub mod products;
pub mod shop_tracking;
pub mod shops;
pub mod videos;

use std::path::PathBuf;
use std::sync::Arc;

use axum::routing::{get, post, put};
use axum::Router;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing_port::{MarketingRepository, TechniqueAnalysis, VideoRepository};
use kilat_core::domain::shop_port::ShopRepository;
use serde::Deserialize;
use uuid::Uuid;

use super::AppState;

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 200;
const DEFAULT_PAGE: i64 = 1;
const DEFAULT_PER_PAGE: i64 = 25;
const MAX_PER_PAGE: i64 = 100;

pub struct MarketingState {
    pub repository: Arc<dyn MarketingRepository>,
    pub shops: Arc<dyn ShopRepository>,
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

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct PageQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub source: Option<String>,
    pub q: Option<String>,
}

fn keep_text(value: Option<&String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

impl PageQuery {
    fn to_filter(&self) -> ListFilter {
        ListFilter {
            source: keep_text(self.source.as_ref()),
            search: keep_text(self.q.as_ref()),
            page: self.page.unwrap_or(DEFAULT_PAGE).max(DEFAULT_PAGE),
            per_page: self
                .per_page
                .unwrap_or(DEFAULT_PER_PAGE)
                .clamp(1, MAX_PER_PAGE),
        }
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
        .route("/ads", get(ad_explorer::list_ads).post(ads::import_ads))
        .route("/advertisers", get(ad_explorer::list_advertisers))
        .route("/ads/csv", post(ads::import_ad_csv))
        .route("/ads/{id}/technique", post(ads::create_technique))
        .route("/techniques", get(ads::list_techniques))
        .route(
            "/videos",
            get(videos::list_videos).post(videos::create_video),
        )
        .route("/videos/{id}", get(videos::get_video))
        .route("/videos/{id}/file", get(videos::get_video_file))
        .route("/shops", get(shops::list_shops))
        .route("/shops/{id}", get(shops::get_shop))
        .route("/shops/{id}/history", get(shops::list_shop_history))
        .route("/shops/{id}/products", get(shops::list_shop_products))
        .route(
            "/shops/{id}/tracked",
            put(shop_tracking::save_shop_tracked).delete(shop_tracking::delete_shop_tracked),
        )
        .route(
            "/shops/tracked/domains",
            get(shop_tracking::list_tracked_domains),
        )
        .route("/collect", post(collect::create_collection))
}
