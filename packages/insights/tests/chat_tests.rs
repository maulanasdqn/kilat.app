use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use kilat_core::domain::video::VideoScript;
use kilat_insights::chat::{ChatClient, ChatConfig};
use serde_json::{json, Value};

async fn start_chat(content: &'static str) -> ChatClient {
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
    ChatClient::new(ChatConfig {
        base_url,
        api_key: "secret".into(),
        model: "test/model".into(),
    })
}

#[tokio::test]
async fn parses_reply_inside_code_fence() {
    let chat =
        start_chat("```json\n{\"scene\":\"a\",\"narration\":\"b\",\"caption\":\"c\"}\n```").await;
    let script: VideoScript = chat.fetch_json("system", "user").await.unwrap();
    assert_eq!(script.narration, "b");
}

#[tokio::test]
async fn returns_error_for_missing_field() {
    let chat = start_chat("{\"scene\":\"a\"}").await;
    let outcome = chat.fetch_json::<VideoScript>("system", "user").await;
    assert!(outcome.unwrap_err().to_string().contains("wrong fields"));
}
