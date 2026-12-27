use std::sync::Arc;

use axum::routing::{delete, get, post, put};
use axum::Router;

use super::batch_writer::batch_wait;
use super::carousel_routes::build_carousel_routes;
use super::post_review::{free, late_note, links, rule, yes};
use super::video_routes::build_video_routes;
use super::{
    blog, late_days, moved_files, place_words, post_batches, post_claims, post_create,
    post_delivery, post_edits, post_groups, post_link, post_pictures, post_plans, post_prices,
    post_products, post_review, post_waiting, post_week, posted_days, posts, product_choices,
    product_links, product_wait, result_answers, results, weekly,
};
use crate::http::AppState;

pub fn build_post_routes() -> Router<Arc<AppState>> {
    build_post_list_routes()
        .merge(build_post_page_routes())
        .merge(build_blog_review_routes())
        .merge(build_result_plan_routes())
        .merge(build_carousel_routes())
        .merge(build_video_routes())
        .merge(build_week_routes())
        .merge(build_yes_routes())
}

fn build_post_list_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/posts",
            get(posts::list_posts).post(post_create::create_post),
        )
        .route("/posts/groups", get(post_groups::list_post_group))
        .route("/posts/allowance", get(posts::get_allowance))
        .route("/posts/products", get(post_products::list_own_products))
        .route(
            "/posts/products/list",
            get(product_choices::list_product_choices),
        )
        .route(
            "/posts/products/link",
            post(product_links::save_product_link),
        )
        .route("/posts/pictures", post(post_pictures::save_picture))
        .route(
            "/posts/{id}",
            get(posts::get_post).delete(post_edits::delete_post),
        )
        .route(
            "/posts/{id}/left-words",
            get(posts::left_words::list_left_words).post(posts::left_words::accept_left_words),
        )
}

fn build_post_page_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/posts/{id}/words", put(post_edits::save_post_words))
        .route(
            "/posts/{id}/pictures",
            get(post_pictures::list_post_pictures),
        )
        .route("/posts/{id}/picture", put(post_pictures::save_post_picture))
        .route("/posts/{id}/before", post(post_edits::restore_words))
        .route("/posts/{id}/changes", post(post_edits::create_change))
        .route(
            "/posts/{id}/files/{place}",
            get(moved_files::read_moved_file),
        )
        .route(
            "/posts/{id}/places/{place}/short",
            post(place_words::create_short_words),
        )
        .route(
            "/posts/{id}/places/{place}/words",
            put(place_words::save_place_words),
        )
        .route("/posts/{id}/price", post(post_prices::read_post_price))
        .route(
            "/posts/{id}/stock",
            post(post_prices::stock_stops::save_stock_choice),
        )
        .route("/posts/{id}/product", post(product_wait::save_post_product))
        .route("/posts/{id}/claims", post(post_claims::save_claim))
        .route("/posts/{id}/used", post(post_claims::save_used))
        .route(
            "/posts/{id}/plan",
            post(post_plans::save_plan).delete(post_plans::delete_plan),
        )
        .route(
            "/posts/{id}/delivery",
            post(post_delivery::start_delivery).delete(post_delivery::stop_delivery),
        )
}

fn build_blog_review_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/blog", get(blog::read_blog).delete(blog::delete_blog))
        .route("/blog/start", post(blog::start_blog))
        .route("/blog/finish", post(blog::connect_blog))
        .route("/blog/password", post(blog::save_blog_password))
        .route("/posts/review", get(post_review::read_review))
        .route("/posts/waiting", get(post_waiting::list_waiting))
        .route("/posts/{id}/review", post(post_review::save_reviewed_plan))
        .route(
            "/posts/{id}/posted",
            post(post_plans::save_posted).put(posted_days::save_posted_day),
        )
        .route("/posts/{id}/mail", post(post_link::send_post_link))
        .route("/posts/{id}/calendar", get(post_plans::read_calendar))
}

fn build_result_plan_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/results", get(results::list_post_results))
        .route("/results/asked", get(result_answers::read_asked_result))
        .route(
            "/results/{id}/{turn}",
            get(results::read_result).put(result_answers::save_result),
        )
        .route(
            "/results/{id}/{turn}/stop",
            post(result_answers::stop_result_question),
        )
        .route("/plan", get(post_week::read_week))
        .route(
            "/plan/late",
            get(late_days::list_late_days).post(late_days::save_late_days),
        )
        .route("/plan/time", get(late_days::read_plan_time))
        .route(
            "/plan/zone",
            put(post_week::zone::save_zone).post(post_week::zone::save_first_zone),
        )
        .route("/ads/{id}/reasons", get(posts::read_ad_reasons))
}

fn build_yes_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/posts/yes", get(yes::list_asked).put(rule::save_yes_rule))
        .route(
            "/posts/{id}/yes",
            put(yes::save_yes).delete(yes::delete_yes),
        )
        .route("/posts/{id}/note", post(late_note::send_late_note))
        .route("/posts/{id}/wish", post(yes::save_wish))
        .route("/posts/{id}/free", post(free::open_held_post))
        .merge(links::build_link_routes())
}

fn build_week_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/plan/ideas", get(weekly::ideas::list_week_ideas))
        .route(
            "/plan/ideas/{key}",
            delete(weekly::ideas::hide_week_idea).put(weekly::ideas::restore_week_idea),
        )
        .route(
            "/plan/writing",
            get(post_batches::read_post_batch).post(post_batches::start_post_batch),
        )
        .route(
            "/plan/weekly",
            get(weekly::page::read_weekly)
                .put(weekly::page::save_weekly)
                .delete(weekly::page::stop_weekly),
        )
        .route("/plan/writing/seen", post(post_batches::save_batch_reader))
        .route(
            "/plan/writing/waiting",
            post(batch_wait::start_waiting_rows),
        )
        .route("/plan/writing/{place}", post(post_batches::start_batch_row))
}
