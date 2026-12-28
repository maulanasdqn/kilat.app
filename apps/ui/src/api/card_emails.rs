use serde::Deserialize;
use serde::Serialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::update_json;
use crate::api::client::update_quiet;
use crate::api::client::ApiError;
use crate::api::plan_calls::load_zone_value;
use crate::api::project_calls::build_card_path;
use crate::api::project_types::ProjectCard;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmailState {
    Writing,
    Asking,
    Ready,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailWords {
    pub subject: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct EmailReason {
    pub text: String,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CardEmail {
    pub state: EmailState,
    pub address: String,
    #[serde(flatten)]
    pub words: EmailWords,
    pub reasons: Vec<EmailReason>,
    pub writer: Option<String>,
    pub problem: Option<String>,
    pub can_write_again: bool,
    pub sent_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct EmailDesk {
    pub email: Option<CardEmail>,
    pub website: Option<String>,
    pub postal_address: Option<String>,
    pub end: Option<String>,
    pub price: Option<i64>,
    pub follow_day: String,
    pub is_abroad: bool,
    pub sent_count: i64,
    pub has_no: bool,
}

type CardPair<'a> = (&'a str, &'a str);

fn build_path((project_id, card_id): CardPair<'_>) -> String {
    format!("{}/email", build_card_path(project_id, card_id))
}

async fn build_zone_path(pair: CardPair<'_>) -> String {
    let zone = load_zone_value().await;
    format!("{}?time_zone={zone}", build_path(pair))
}

pub async fn load_email(pair: CardPair<'_>) -> Result<EmailDesk, ApiError> {
    fetch_json(&build_zone_path(pair).await).await
}

pub async fn write_email(pair: CardPair<'_>, is_in_us: bool) -> Result<EmailDesk, ApiError> {
    let body = json!({ "is_in_us": is_in_us });
    send_json(&build_zone_path(pair).await, &body).await
}

pub async fn save_email(pair: CardPair<'_>, words: &EmailWords) -> Result<EmailDesk, ApiError> {
    update_json(&build_zone_path(pair).await, words).await
}

pub async fn save_sent(pair: CardPair<'_>, day: &str) -> Result<ProjectCard, ApiError> {
    send_json(
        &format!("{}/sent", build_path(pair)),
        &json!({ "day": day }),
    )
    .await
}

pub async fn save_no(pair: CardPair<'_>) -> Result<ProjectCard, ApiError> {
    send_json(&format!("{}/no", build_path(pair)), &json!({})).await
}

pub async fn save_postal_address(address: &str) -> Result<(), ApiError> {
    update_quiet("/brand/postal-address", &json!({ "address": address })).await
}
