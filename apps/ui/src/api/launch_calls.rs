use serde::Deserialize;
use serde::Serialize;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::ApiError;

#[derive(Serialize)]
pub struct LaunchRequest {
    pub email: String,
    pub source: Option<String>,
    pub key: Option<String>,
}

#[derive(Deserialize)]
pub struct LaunchAnswer {
    pub key: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LaunchSource {
    pub source: Option<String>,
    pub count: i64,
}

pub async fn save_launch_visitor(request: &LaunchRequest) -> Result<LaunchAnswer, ApiError> {
    send_json("/launch/visitors", request).await
}

pub async fn load_launch_sources() -> Result<Vec<LaunchSource>, ApiError> {
    fetch_json("/admin/launch/sources").await
}
