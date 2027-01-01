use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::Utc;
use kilat_core::domain::discord::RequestEnd;
use kilat_core::domain::discord_call::{read_discord_call, DiscordCall, PickedMessage};
use kilat_core::domain::error::DomainError;
use serde_json::{json, Value};

use super::DiscordSetup;
use crate::http::AppState;

const SIGNATURE_HEADER: &str = "x-signature-ed25519";
const TIME_HEADER: &str = "x-signature-timestamp";
const PONG: u8 = 1;
const MESSAGE_ANSWER: u8 = 4;
const ONLY_FOR_YOU: u8 = 64;
const SAVED: &str = "Saved in kilat";
const KNOWN: &str = "This message is in kilat already";
const FULL: &str = "Your list in kilat is full. Delete a request there, then try again";
const WORDS_ONLY: &str = "kilat saves only messages with words. This message has none";
const PRIVATE: &str = "kilat saves only messages from a server";
const UNKNOWN_PERSON: &str = "kilat does not know you yet. Open kilat, then connect Discord";
const FAILED: &str = "kilat did not save this message. Try again";

fn build_answer(text: &str) -> Value {
    json!({ "type": MESSAGE_ANSWER, "data": { "content": text, "flags": ONLY_FOR_YOU } })
}

fn is_from_discord(setup: &DiscordSetup, headers: &HeaderMap, body: &[u8]) -> bool {
    let read = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    let (Some(signature), Some(time)) = (read(SIGNATURE_HEADER), read(TIME_HEADER)) else {
        return false;
    };
    setup.key.is_match(signature, (time, body))
}

async fn save_message(
    setup: &DiscordSetup,
    message: PickedMessage,
) -> Result<&'static str, DomainError> {
    let Some(person_id) = setup.requests.find_person(&message.user_id).await? else {
        return Ok(UNKNOWN_PERSON);
    };
    if message.draft.text.is_empty() {
        return Ok(WORDS_ONLY);
    }
    let request = message.draft.build_request(person_id, Utc::now());
    Ok(
        match setup.requests.save_request(person_id, &request).await? {
            RequestEnd::Saved => SAVED,
            RequestEnd::Known => KNOWN,
            RequestEnd::Full => FULL,
        },
    )
}

#[utoipa::path(post, path = "/api/v1/discord/calls", tag = "Discord",
    request_body(content = String, content_type = "application/json", description = "A signed call of Discord"),
    responses((status = 200, description = "The answer that Discord shows only to the person who tapped"),
              (status = 401, description = "The signature is not from Discord")))]
pub async fn read_call(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let setup = state.accounts.discord.as_ref();
    let Some(setup) = setup.filter(|setup| is_from_discord(setup, &headers, &body)) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Ok(call) = serde_json::from_slice::<Value>(&body) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let answer = match read_discord_call(&call) {
        DiscordCall::Ping => json!({ "type": PONG }),
        DiscordCall::Private => build_answer(PRIVATE),
        DiscordCall::Other => build_answer(FAILED),
        DiscordCall::Message(message) => match save_message(setup, *message).await {
            Ok(text) => build_answer(text),
            Err(error) => {
                tracing::error!(%error, "A Discord message was not saved.");
                build_answer(FAILED)
            }
        },
    };
    Json(answer).into_response()
}
