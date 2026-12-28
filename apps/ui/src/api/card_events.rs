use serde::Deserialize;
use serde_json::json;

use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::project_calls::build_card_path;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CardStep {
    Note {
        text: String,
    },
    Added {
        status: String,
    },
    Moved {
        from: String,
        to: String,
    },
    Changed {
        fields: Vec<String>,
    },
    Emailed {
        address: String,
        subject: String,
        text: String,
    },
    SaidNo {
        address: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CardEvent {
    pub id: String,
    pub person_id: Option<String>,
    #[serde(flatten)]
    pub step: CardStep,
    pub created_at: String,
}

fn build_path((project_id, card_id): (&str, &str)) -> String {
    format!("{}/events", build_card_path(project_id, card_id))
}

pub async fn list_events(pair: (&str, &str)) -> Result<Vec<CardEvent>, ApiError> {
    fetch_json(&build_path(pair)).await
}

pub async fn add_note(pair: (&str, &str), text: &str) -> Result<CardEvent, ApiError> {
    send_json(&build_path(pair), &json!({ "text": text })).await
}

pub async fn delete_note(pair: (&str, &str), id: &str) -> Result<(), ApiError> {
    delete_quiet(&format!("{}/{id}", build_path(pair))).await
}
