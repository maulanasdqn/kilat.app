use serde::Deserialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Leaving {
    pub last_day: String,
    pub brands: i64,
    pub posts: i64,
    pub planned: i64,
    pub other_people: i64,
    pub plan: Option<LeavingPlan>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct LeavingPlan {
    pub days_left: i64,
    pub is_ending: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct LeftAccount {
    pub left_on: String,
    pub last_day: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub brands: i64,
    pub posts: i64,
    pub paid_until: Option<String>,
}

pub async fn load_leaving() -> Result<Leaving, ApiError> {
    fetch_json("/account/leaving").await
}

pub async fn delete_account(password: String) -> Result<(), ApiError> {
    send_quiet("/account/leaving", &json!({ "password": password })).await
}

pub async fn load_left() -> Result<LeftAccount, ApiError> {
    fetch_json("/account/left").await
}

pub async fn restore_account() -> Result<(), ApiError> {
    send_quiet("/account/left/restore", &()).await
}
