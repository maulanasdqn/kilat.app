pub mod ad_explorer;
pub mod ads;
pub mod collect;
mod csv_rows;
pub mod export;
pub mod folders;
pub mod media;
pub mod products;
pub mod search;
pub mod shop_tracking;
pub mod shops;
pub mod videos;

use std::sync::Arc;

use axum::routing::{delete, get, post, put};
use axum::Router;
use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::folder_port::FolderRepository;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing_port::{
    MarketingRepository, TechniqueAnalysis, VideoQueue, VideoRepository,
};
use kilat_core::domain::media_port::MediaStore;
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
    pub folders: Arc<dyn FolderRepository>,
    pub videos: Arc<dyn VideoRepository>,
    pub video_queue: Arc<dyn VideoQueue>,
    pub analysis: Option<Arc<dyn TechniqueAnalysis>>,
    pub media: Arc<dyn MediaStore>,
    pub images: Arc<ImageMirror>,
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

fn find_trimmed_text(value: Option<&String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

impl PageQuery {
    pub(super) fn to_filter(&self) -> ListFilter {
        ListFilter {
            source: find_trimmed_text(self.source.as_ref()),
            search: find_trimmed_text(self.q.as_ref()),
            page: self.page.unwrap_or(DEFAULT_PAGE).max(DEFAULT_PAGE),
            per_page: self
                .per_page
                .unwrap_or(DEFAULT_PER_PAGE)
                .clamp(1, MAX_PER_PAGE),
        }
    }
}

fn build_missing_error(entity: &str, id: Uuid) -> DomainError {
    DomainError::NotFound(format!("{entity} {id}"))
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .merge(build_product_routes())
        .merge(build_ad_routes())
        .merge(build_library_routes())
        .merge(build_shop_routes())
        .route("/search", get(search::find_matches))
        .route("/media/mirror", post(media::save_images))
        .route("/media/{*key}", get(media::get_media))
        .route("/collect", post(collect::create_collection))
}

fn build_product_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/products",
            get(products::list_products).post(products::import_products),
        )
        .route("/products/csv", post(products::import_product_csv))
        .route("/products/export", get(export::export_products))
        .route("/products/{id}/history", get(products::list_history))
}

fn build_ad_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/ads", get(ad_explorer::list_ads).post(ads::import_ads))
        .route("/ads/csv", post(ads::import_ad_csv))
        .route("/ads/export", get(export::export_ads))
        .route("/ads/{id}/technique", post(ads::create_technique))
        .route("/advertisers", get(ad_explorer::list_advertisers))
        .route("/advertisers/export", get(export::export_advertisers))
        .route("/techniques", get(ads::list_techniques))
}

fn build_library_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/videos",
            get(videos::list_videos).post(videos::create_video),
        )
        .route("/videos/{id}", get(videos::get_video))
        .route("/videos/{id}/file", get(videos::get_video_file))
        .route(
            "/folders",
            get(folders::list_folders).post(folders::create_folder),
        )
        .route("/folders/{id}", delete(folders::delete_folder))
        .route(
            "/folders/{id}/bookmarks",
            get(folders::list_bookmarks).post(folders::save_bookmark),
        )
        .route(
            "/folders/{id}/bookmarks/{bookmark_id}",
            delete(folders::delete_bookmark),
        )
}

fn build_shop_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/shops", get(shops::list_shops))
        .route("/shops/export", get(export::export_shops))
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
}
