pub mod ad_explorer;
pub mod ads;
pub mod advertisers;
pub mod brand;
pub mod brand_ads;
pub mod brand_follows;
pub mod brand_setup;
pub mod collect;
mod csv_rows;
pub mod export;
pub mod folders;
pub mod media;
pub mod product_page;
pub mod products;
pub mod search;
pub mod shop_tracking;
pub mod shops;
pub mod videos;

use std::sync::Arc;

use axum::routing::{delete, get, post, put};
use axum::Router;
use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::domain::brand_profile::BrandRepository;
use kilat_core::domain::country::validate_countries;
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
    pub brands: Arc<dyn BrandRepository>,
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

fn keep_text(value: Option<&String>) -> Option<String> {
    value
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn read_countries(value: Option<&String>) -> Result<Vec<String>, DomainError> {
    let text = keep_text(value).unwrap_or_default();
    validate_countries(text.split(',').filter(|code| !code.trim().is_empty()))
}

impl PageQuery {
    fn build_source(source: Option<String>) -> Self {
        Self {
            page: None,
            per_page: None,
            source,
            q: None,
        }
    }

    pub(super) fn to_filter(&self) -> ListFilter {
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
    DomainError::NotFound(format!("kilat does not have the {entity} {id}"))
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/products",
            get(products::list_products).post(products::import_products),
        )
        .route("/products/csv", post(products::import_product_csv))
        .route("/products/export", get(export::export_products))
        .route("/ads/export", get(export::export_ads))
        .route("/advertisers/export", get(export::export_advertisers))
        .route("/shops/export", get(export::export_shops))
        .route("/search", get(search::find_matches))
        .route("/media/mirror", post(media::save_images))
        .route("/media/{*key}", get(media::get_media))
        .route("/products/currencies", get(products::list_currencies))
        .route("/products/{id}", get(product_page::find_product))
        .route("/products/{id}/history", get(products::list_history))
        .route("/ads", get(ad_explorer::list_ads).post(ads::import_ads))
        .route("/advertisers", get(advertisers::list_advertisers))
        .route("/ads/csv", post(ads::import_ad_csv))
        .route("/ads/{id}", get(ad_explorer::find_ad))
        .route("/ads/{id}/versions", get(ad_explorer::list_ad_versions))
        .route("/ads/{id}/technique", post(ads::create_technique))
        .route("/techniques", get(ads::list_techniques))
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
        .route("/countries", get(brand::list_countries))
        .route("/languages", get(brand::list_languages))
        .route("/brand", get(brand::find_brand).put(brand::save_brand))
        .route("/brand/site", post(brand_setup::read_brand_site))
        .route("/brand/told", post(brand_setup::start_told_brand))
        .route("/brand/ads", get(brand_ads::list_brand_ads))
        .route("/brand/rivals", get(brand_ads::list_rival_names))
        .route("/brand/types", get(brand_ads::list_type_names))
        .route("/brand/hidden", post(brand_ads::hide_brand_ad))
        .route("/brand/countries", put(brand::save_brand_countries))
        .route(
            "/brands/followed",
            get(brand_follows::list_followed_brands)
                .post(brand_follows::save_followed_brand)
                .delete(brand_follows::delete_followed_brand),
        )
        .route("/niches", get(shops::list_niches))
        .route("/shops", get(shops::list_shops))
        .route("/shops/{id}", get(shops::get_shop))
        .route("/shops/{id}/history", get(shops::list_shop_history))
        .route("/shops/{id}/products", get(shops::list_shop_products))
        .route(
            "/shops/{id}/tracked",
            put(shop_tracking::save_shop_tracked).delete(shop_tracking::delete_shop_tracked),
        )
        .route("/shops/tracked", post(shop_tracking::create_shop_tracked))
        .route(
            "/shops/tracked/domains",
            get(shop_tracking::list_tracked_domains),
        )
        .route("/collect", post(collect::create_collection))
}
