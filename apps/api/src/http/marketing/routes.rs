use std::sync::Arc;

use axum::routing::{delete, get, post, put};
use axum::Router;

use super::{
    ad_explorer, ads, advertisers, boards, bookmark_save, bookmarks, brand, brand_ads, brand_daily,
    brand_follows, brand_rivals, brand_search, brand_setup, brand_week, collect, export, folders,
    media, post_claims, post_create, post_edits, post_pictures, post_plans, post_prices,
    post_products, post_review, post_videos, post_waiting, post_week, posts, product_page,
    products, search, searches, shared, shared_answers, shop_tracking, shops, videos,
    waiting_shops,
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

fn build_post_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/posts",
            get(posts::list_posts).post(post_create::create_post),
        )
        .route("/posts/allowance", get(posts::get_allowance))
        .route("/posts/products", get(post_products::list_own_products))
        .route("/posts/pictures", post(post_pictures::save_picture))
        .route(
            "/posts/{id}",
            get(posts::get_post).delete(post_edits::delete_post),
        )
        .route("/posts/{id}/words", put(post_edits::save_post_words))
        .route("/posts/{id}/before", post(post_edits::restore_words))
        .route("/posts/{id}/changes", post(post_edits::create_change))
        .route(
            "/posts/{id}/video",
            get(post_videos::read_post_video).put(post_videos::save_post_video),
        )
        .route(
            "/posts/{id}/video/claims",
            post(post_videos::save_video_claim),
        )
        .route("/posts/{id}/price", post(post_prices::read_post_price))
        .route("/posts/{id}/claims", post(post_claims::save_claim))
        .route("/posts/{id}/used", post(post_claims::save_used))
        .route(
            "/posts/{id}/plan",
            post(post_plans::save_plan).delete(post_plans::delete_plan),
        )
        .route("/posts/review", get(post_review::read_review))
        .route("/posts/waiting", get(post_waiting::list_waiting))
        .route("/posts/{id}/review", post(post_review::save_reviewed_plan))
        .route("/posts/{id}/posted", post(post_plans::save_posted))
        .route("/posts/{id}/calendar", get(post_plans::read_calendar))
        .route("/plan", get(post_week::read_week))
        .route("/plan/zone", put(post_week::save_zone))
        .route("/ads/{id}/reasons", get(posts::read_ad_reasons))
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
        .route("/ads/{id}", get(ad_explorer::find_ad))
        .route("/ads/{id}/versions", get(ad_explorer::list_ad_versions))
        .route("/ads/{id}/technique", post(ads::create_technique))
        .route("/advertisers", get(advertisers::list_advertisers))
        .route("/advertisers/export", get(export::export_advertisers))
        .route("/techniques", get(ads::list_techniques))
}

fn build_brand_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/countries", get(brand::list_countries))
        .route("/languages", get(brand::list_languages))
        .route("/brand", get(brand::find_brand).put(brand::save_brand))
        .route("/brand/countries", put(brand::save_brand_countries))
        .route("/brand/site", post(brand_setup::read_brand_site))
        .route("/brand/search", get(brand_search::find_brand_search))
        .route("/brand/told", post(brand_setup::start_told_brand))
        .route("/brand/ads", get(brand_ads::list_brand_ads))
        .route("/brand/week", get(brand_week::find_brand_week))
        .route("/brand/rivals", get(brand_rivals::list_rivals))
        .route("/brand/types", get(brand_ads::list_type_names))
        .route("/brand/hidden", post(brand_ads::hide_brand_ad))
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
