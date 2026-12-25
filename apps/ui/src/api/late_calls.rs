use serde::Deserialize;
use serde::Serialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;
use crate::api::plan_calls::load_zone_value;
use crate::api::plan_types::PlanTime;
use crate::api::post_types::Post;
use crate::clock::load_clock;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct LatePost {
    pub post: Post,
    pub time: PlanTime,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct NewDay {
    id: String,
    date: String,
    time: String,
}

pub async fn load_late_posts() -> Result<Vec<LatePost>, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!("/plan/late?time_zone={zone}")).await
}

pub async fn load_time_name(date: &str, time: &str) -> Result<PlanTime, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!(
        "/plan/time?date={date}&time={time}&time_zone={zone}"
    ))
    .await
}

pub async fn save_late_days(rows: Vec<LatePost>) -> Result<(), ApiError> {
    let days = rows.into_iter().map(|row| NewDay {
        id: row.post.id,
        date: row.time.date,
        time: row.time.time,
    });
    let days: Vec<NewDay> = days.collect();
    let body = json!({ "posts": days, "is_half_day": load_clock().await });
    send_quiet("/plan/late", &body).await
}
