use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::update_json;
use crate::api::client::update_quiet;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::early::add_zone;
use crate::api::plan_types::NewTime;
use crate::api::plan_types::PostPlace;
use crate::api::plan_types::PostReview;
use crate::api::plan_types::PostWeek;
use crate::api::plan_types::PostedDay;
use crate::api::post_types::Post;
use crate::browser_time::load_time_zone;
use crate::clock::load_clock;

pub async fn load_zone_value() -> String {
    load_clock().await;
    load_time_zone().await.replace('+', "%2B")
}

pub async fn load_review() -> Result<PostReview, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!("/posts/review?time_zone={zone}")).await
}

pub async fn save_reviewed_plan(
    post: &Post,
    places: &[PostPlace],
    time: &NewTime,
) -> Result<PostReview, ApiError> {
    let body = json!({
        "words": post.words,
        "image_key": post.product.image_key,
        "places": places,
        "time": time,
        "time_zone": load_time_zone().await,
        "is_half_day": load_clock().await,
    });
    send_json(&format!("/posts/{}/review", post.id), &body).await
}

pub fn build_week_path(week: i32) -> String {
    format!("/plan?week={week}")
}

pub async fn load_plan_week(week: i32) -> Result<PostWeek, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&add_zone(&build_week_path(week), &zone)).await
}

pub async fn save_places(id: &str, places: &[PostPlace]) -> Result<Post, ApiError> {
    let body = json!({
        "places": places,
        "time_zone": load_time_zone().await,
        "is_half_day": load_clock().await,
    });
    send_json(&format!("/posts/{id}/plan"), &body).await
}

pub async fn save_plan_time(id: &str, time: &NewTime) -> Result<Post, ApiError> {
    let body = json!({ "time": time, "is_half_day": load_clock().await });
    send_json(&format!("/posts/{id}/plan"), &body).await
}

pub async fn delete_plan(id: &str) -> Result<Post, ApiError> {
    send_action(&format!("/posts/{id}/plan"), ApiAction::Delete).await
}

pub async fn save_posted(id: &str, place: PostPlace) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/posted"), &json!({ "place": place })).await
}

pub async fn save_posted_day(
    id: &str,
    (place, posted_at): (PostPlace, &str),
    day: &PostedDay,
) -> Result<Post, ApiError> {
    let body = json!({ "place": place, "posted_at": posted_at, "day": day });
    update_json(&format!("/posts/{id}/posted"), &body).await
}

pub async fn send_post_link(id: &str) -> Result<(), ApiError> {
    send_quiet(&format!("/posts/{id}/mail"), &json!({})).await
}

pub async fn save_first_zone() {
    let body = json!({ "time_zone": load_time_zone().await });
    let _ = send_quiet("/plan/zone", &body).await;
}

pub async fn save_time_zone(name: &str) -> Result<(), ApiError> {
    update_quiet("/plan/zone", &json!({ "time_zone": name })).await
}
