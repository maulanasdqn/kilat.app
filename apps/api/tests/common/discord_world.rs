use std::fmt::Write;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use kilat_api::http::build_router;
use kilat_api::http::discord::DiscordSetup;
use kilat_core::adapter::memory::{FakeDiscord, MemoryDiscordRepository};
use kilat_core::infrastructure::signature_key::SignatureKey;
use ring::signature::Ed25519KeyPair;
use serde_json::{json, Value};
use tower::ServiceExt;

use super::account_world::AccountWorld;

const DISCORD_SEED: [u8; 32] = [7; 32];
const DISCORD_KEY: &str = "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c";

pub fn build_discord() -> Option<DiscordSetup> {
    Some(DiscordSetup {
        requests: Arc::new(MemoryDiscordRepository::default()),
        login: Arc::new(FakeDiscord),
        key: SignatureKey::parse(DISCORD_KEY)?,
    })
}

pub fn build_call(message_id: &str, text: &str) -> Value {
    json!({
        "type": 2, "guild_id": "11", "channel_id": "22",
        "guild": { "id": "11", "name": "Coffee Makers Club" },
        "channel": { "id": "22", "name": "where-to-buy" },
        "member": { "user": { "id": "44", "username": "seller" } },
        "data": { "type": 3, "target_id": message_id, "resolved": { "messages": { message_id: {
            "id": message_id, "channel_id": "22", "content": text,
            "timestamp": "2027-01-01T10:00:00.000000+00:00",
            "author": { "id": "66", "username": "maya.brews", "avatar": "abc" }
        } } } }
    })
}

pub fn build_signature(body: &str) -> String {
    let pair = Ed25519KeyPair::from_seed_unchecked(&DISCORD_SEED).unwrap();
    let signature = pair.sign(format!("100{body}").as_bytes());
    let bytes = signature.as_ref().iter();
    bytes.fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

pub async fn send_signed(world: &AccountWorld, body: &str, signature: &str) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/discord/calls")
        .header("content-type", "application/json")
        .header("X-Signature-Ed25519", signature)
        .header("X-Signature-Timestamp", "100");
    let request = request.body(Body::from(body.to_string())).unwrap();
    let answer = build_router(world.state.clone()).oneshot(request).await;
    let answer = answer.unwrap();
    let status = answer.status();
    let bytes = axum::body::to_bytes(answer.into_body(), usize::MAX).await;
    let json = serde_json::from_slice(&bytes.unwrap()).unwrap_or(Value::Null);
    (status, json)
}

pub async fn save_message(world: &AccountWorld, call: &Value) -> String {
    let body = call.to_string();
    let (status, answer) = send_signed(world, &body, &build_signature(&body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&answer["type"], &answer["data"]["flags"]),
        (&json!(4), &json!(64))
    );
    answer["data"]["content"].as_str().unwrap().to_string()
}
