use std::sync::Arc;

use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use kilat_core::domain::brand_voice::BrandReader;
use kilat_core::domain::video::VideoScript;
use kilat_insights::chat::{ChatApi, ChatConfig};
use kilat_insights::voice_reader::VoiceReader;
use serde_json::{json, Value};

async fn start_chat(content: &'static str) -> ChatApi {
    let reply = move |headers: HeaderMap, Json(body): Json<Value>| async move {
        if headers["authorization"] != "Bearer secret" || body["model"] != "test/model" {
            return Err(StatusCode::UNAUTHORIZED);
        }
        Ok(Json(
            json!({ "choices": [{ "message": { "content": content } }] }),
        ))
    };
    let app = Router::new().route("/chat/completions", post(reply));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    ChatApi::new(ChatConfig {
        base_url,
        api_key: "secret".into(),
        model: "test/model".into(),
    })
}

#[tokio::test]
async fn parse_reply_in_fence() {
    let chat =
        start_chat("```json\n{\"scene\":\"a\",\"narration\":\"b\",\"caption\":\"c\"}\n```").await;
    let script: VideoScript = chat.fetch_json("system", "user").await.unwrap();
    assert_eq!(script.narration, "b");
}

#[tokio::test]
async fn parse_fails_missing_field() {
    let chat = start_chat("{\"scene\":\"a\"}").await;
    let outcome = chat.fetch_json::<VideoScript>("system", "user").await;
    assert!(outcome.unwrap_err().to_string().contains("wrong fields"));
}

#[tokio::test]
async fn read_voice_of_shop() {
    let chat = start_chat("{\"buyers\":\"People who bake.\",\"tone\":\"not shown\"}").await;
    let reader = VoiceReader::new(Arc::new(chat));
    let voice = reader.read_voice("We sell flour").await.unwrap();
    assert_eq!(
        (voice.buyers.as_str(), voice.tone.as_str()),
        ("People who bake", "")
    );
}
