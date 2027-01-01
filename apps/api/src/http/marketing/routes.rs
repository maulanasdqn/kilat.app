use std::sync::Arc;

use axum::routing::{delete, get, post, put};
use axum::Router;

use super::boards::{added_ads, added_links};
use super::post_routes::build_post_routes;
use super::{
    ad_explorer, ads, advertisers, boards, bookmark_save, bookmarks, brand, brand_ads, brand_daily,
    brand_follows, brand_rivals, brand_search, brand_setup, brand_week, collect, export, folders,
    media, product_page, products, questions, rival_page, search, searches, shared, shared_answers,
    shop_tracking, shops, videos, waiting_shops,
};
use crate::http::AppState;

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .merge(build_product_routes())
        .merge(build_ad_routes())
        .merge(build_brand_routes())
        .merge(build_post_routes())
        .merge(build_library_routes())
        .merge(build_board_routes())
        .merge(build_shared_routes())
        .merge(build_shop_routes())
        .route("/search", get(search::find_matches))
        .route("/media/mirror", post(media::save_images))
        .route("/media/{*key}", get(media::get_media))
        .route(
            "/collect",
            get(collect::find_collection).post(collect::create_collection),
        )
        .route("/collect/failed", post(collect::retry_failed))
        .route("/collect/brands", post(brand_daily::start_daily_part))
        .route(
            "/searches",
            get(searches::find_word_search).post(searches::start_word_search),
        )
        .route("/searches/recent", get(searches::list_recent_searches))
}

fn build_product_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/products",
            get(products::list_products).post(products::import_products),
        )
        .route("/products/csv", post(products::import_product_csv))
        .route("/products/export", get(export::export_products))
        .route("/products/currencies", get(products::list_currencies))
        .route("/products/{id}", get(product_page::find_product))
        .route("/products/{id}/history", get(products::list_history))
}

fn build_ad_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/ads", get(ad_explorer::list_ads).post(ads::import_ads))
        .route("/ads/csv", post(ads::import_ad_csv))
        .route("/ads/export", get(export::export_ads))
        .route("/ads/added/links", post(added_links::read_ad_link))
        .route("/ads/added/pictures", post(added_ads::add_screenshot))
        .route(
            "/ads/added/{id}",
            get(added_ads::find_added_ad).put(added_ads::save_ad_words),
        )
        .route(
            "/ads/added/{id}/picture",
            put(added_ads::replace_ad_picture),
        )
        .route("/ads/{id}", get(ad_explorer::find_ad))
        .route("/ads/{id}/versions", get(ad_explorer::list_ad_versions))
        .route(
            "/ads/{id}/versions/bookmarks",
            post(boards::bookmark_versions::save_all_versions),
        )
        .route("/ads/{id}/technique", post(ads::create_technique))
        .route("/advertisers", get(advertisers::list_advertisers))
        .route("/advertisers/export", get(export::export_advertisers))
        .route("/techniques", get(ads::list_techniques))
        .route("/questions", get(questions::list_questions))
        .route(
            "/questions/waiting",
            get(questions::visits::count_waiting_questions),
        )
        .route("/questions/looks", post(questions::own::start_own_look))
        .route("/questions/{id}", get(questions::get_question))
        .route(
            "/questions/{id}/hidden",
            post(questions::own::hide_question).delete(questions::own::show_question),
        )
}

fn build_brand_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/countries", get(brand::list_countries))
        .route("/languages", get(brand::list_languages))
        .route("/brand", get(brand::find_brand).put(brand::save_brand))
        .route("/brand/countries", put(brand::save_brand_countries))
        .route("/brand/language", put(brand::save_brand_language))
        .route("/brand/site", post(brand_setup::read_brand_site))
        .route("/brand/search", get(brand_search::find_brand_search))
        .route("/brand/told", post(brand_setup::start_told_brand))
        .route("/brand/ads", get(brand_ads::list_brand_ads))
        .route("/brand/week", get(brand_week::find_brand_week))
        .route("/brand/rivals", get(brand_rivals::list_rivals))
        .route("/brand/types", get(brand_ads::list_type_names))
        .route("/brand/hidden", post(brand_ads::hide_brand_ad))
        .route("/brands/page", get(rival_page::find_rival_page))
        .route(
            "/brands/followed",
            get(brand_follows::list_followed_brands)
                .post(brand_follows::save_followed_brand)
                .delete(brand_follows::delete_followed_brand),
        )
}

fn build_library_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/videos",
            get(videos::list_videos).post(videos::create_video),
        )
        .route("/videos/{id}", get(videos::get_video))
        .route("/videos/{id}/file", get(videos::get_video_file))
}

fn build_board_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/bookmarks",
            get(bookmarks::list_saved).post(bookmark_save::save_to_last),
        )
        .route(
            "/folders",
            get(folders::list_folders).post(folders::create_folder),
        )
        .route(
            "/folders/{id}",
            get(boards::find_board).delete(folders::delete_folder),
        )
        .route("/folders/{id}/restore", post(folders::restore_folder))
        .route(
            "/folders/{id}/share",
            put(boards::open_share).delete(boards::close_share),
        )
        .route(
            "/folders/{id}/bookmarks",
            get(bookmarks::list_bookmarks).post(bookmark_save::save_bookmark),
        )
        .route(
            "/folders/{id}/bookmarks/{bookmark_id}",
            delete(bookmarks::delete_bookmark),
        )
        .route(
            "/folders/{id}/bookmarks/{bookmark_id}/restore",
            post(bookmarks::restore_bookmark),
        )
        .route(
            "/folders/{id}/bookmarks/{bookmark_id}/note",
            put(bookmarks::save_note),
        )
}

fn build_shared_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/shared/{token}", get(shared::find_shared_board))
        .route("/shared/{token}/likes", post(shared_answers::save_like))
        .route(
            "/shared/{token}/comments",
            post(shared_answers::save_comment),
        )
}

fn build_shop_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/niches", get(shops::list_niches))
        .route("/shops", get(shops::list_shops))
        .route("/shops/export", get(export::export_shops))
        .route("/shops/{id}", get(shops::get_shop))
        .route("/shops/{id}/figures", get(shops::figures::get_shop_figures))
        .route("/shops/{id}/tiktok", get(shops::tiktok::get_shop_tiktok))
        .route("/shops/{id}/history", get(shops::list_shop_history))
        .route("/shops/{id}/products", get(shops::list_shop_products))
        .route(
            "/shops/{id}/tracked",
            put(shop_tracking::save_shop_tracked).delete(shop_tracking::delete_shop_tracked),
        )
        .route("/shops/tracked", post(shop_tracking::create_shop_tracked))
        .route(
            "/shops/waiting",
            get(waiting_shops::list_waiting_shops).delete(waiting_shops::delete_waiting_shop),
        )
        .route(
            "/shops/tracked/domains",
            get(shop_tracking::list_tracked_domains),
        )
}
