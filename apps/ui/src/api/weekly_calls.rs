use serde_json::json;

use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::update_json;
use crate::api::client::ApiError;
use crate::api::plan_calls::load_zone_value;
use crate::api::plan_types::PostPlace;
use crate::api::weekly_types::WeeklyPosts;
use crate::browser_time::load_time_zone;

pub async fn load_weekly() -> Result<WeeklyPosts, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!("/plan/weekly?time_zone={zone}")).await
}

pub async fn save_weekly(count: usize, places: &[PostPlace]) -> Result<WeeklyPosts, ApiError> {
    let zone = load_time_zone().await;
    let body = json!({ "count": count, "places": places, "time_zone": zone });
    update_json("/plan/weekly", &body).await
}

pub async fn stop_weekly() -> Result<(), ApiError> {
    delete_quiet("/plan/weekly").await
}
