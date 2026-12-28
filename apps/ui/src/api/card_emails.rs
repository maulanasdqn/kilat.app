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
    Unread,
    Ready,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailWords {
    pub subject: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct EmailWish {
    pub is_in_us: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<EmailWords>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct EmailReason {
    pub text: String,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CardEmail {
    pub state: EmailState,
    pub turn: i64,
    pub address: String,
    #[serde(flatten)]
    pub words: EmailWords,
    pub own_words: Option<EmailWords>,
    pub reasons: Vec<EmailReason>,
    pub writer: Option<String>,
    pub problem: Option<String>,
    pub can_write_again: bool,
    pub sent_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct EmailDesk {
    pub email: Option<CardEmail>,
    pub next_turn: Option<i64>,
    pub website: Option<String>,
    pub must_ask_website: bool,
    pub postal_address: Option<String>,
    pub end: Option<String>,
    pub price: Option<i64>,
    pub follow_day: String,
    pub is_abroad: bool,
    pub sent_count: i64,
    pub has_no: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct EmailRow {
    pub card_id: String,
    pub title: String,
    pub turn: i64,
    pub subject: Option<String>,
    pub value: Option<i64>,
    pub quiet_days: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MissingAddress {
    pub card_id: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct EmailList {
    pub emails: Vec<EmailRow>,
    pub missing: Vec<MissingAddress>,
    pub closed: Vec<String>,
}

impl EmailDesk {
    pub fn find_open_email(&self) -> Option<&CardEmail> {
        self.email.as_ref().filter(|email| email.sent_at.is_none())
    }

    pub fn get_turn(&self) -> i64 {
        let open = self.find_open_email().map(|email| email.turn);
        open.or(self.next_turn).unwrap_or(1)
    }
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

pub async fn load_email_list(project_id: &str) -> Result<EmailList, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!("/projects/{project_id}/emails?time_zone={zone}")).await
}

pub async fn write_email(pair: CardPair<'_>, wish: &EmailWish) -> Result<EmailDesk, ApiError> {
    send_json(&build_zone_path(pair).await, wish).await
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
