use std::sync::Arc;

use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use kilat_core::adapter::memory::MemoryCustomerRepository;
use kilat_core::domain::ai_cost::{AiCost, AiTask, AiWork};
use kilat_core::domain::brand_voice::BrandReader;
use kilat_core::domain::video::VideoScript;
use kilat_insights::chat::{ChatApi, ChatConfig};
use kilat_insights::voice_reader::VoiceReader;
use serde_json::{json, Value};
use uuid::Uuid;

type Costs = Arc<MemoryCustomerRepository>;

const TASK: AiTask = AiTask {
    work: AiWork::Post,
    workspace_id: None,
};

async fn start_chat(content: &'static str) -> (ChatApi, Costs) {
    let reply = move |headers: HeaderMap, Json(body): Json<Value>| async move {
        if headers["authorization"] != "Bearer secret" || body["model"] != "test/model" {
            return Err(StatusCode::UNAUTHORIZED);
        }
        Ok(Json(
            json!({ "choices": [{ "message": { "content": content } }], "usage": { "cost": 0.02 } }),
        ))
    };
    let app = Router::new().route("/chat/completions", post(reply));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let costs = Costs::default();
    let config = ChatConfig {
        base_url,
        api_key: "secret".into(),
        model: "test/model".into(),
    };
    (ChatApi::new(config, costs.clone()), costs)
}

fn list_costs(costs: &Costs) -> Vec<AiCost> {
    costs.costs.lock().unwrap().clone()
}

#[tokio::test]
async fn parse_reply_in_fence() {
    let (chat, costs) =
        start_chat("```json\n{\"scene\":\"a\",\"narration\":\"b\",\"caption\":\"c\"}\n```").await;
    let script: VideoScript = chat.fetch_json(TASK, ("system", "user")).await.unwrap();
    assert_eq!(script.narration, "b");
    let wanted = AiCost {
        task: TASK,
        dollars: 0.02,
    };
    assert_eq!(list_costs(&costs), [wanted]);
}

#[tokio::test]
async fn parse_fails_missing_field() {
    let (chat, costs) = start_chat("{\"scene\":\"a\"}").await;
    let outcome = chat
        .fetch_json::<VideoScript>(TASK, ("system", "user"))
        .await;
    assert!(outcome.unwrap_err().to_string().contains("wrong fields"));
    assert_eq!(list_costs(&costs).len(), 1);
}

#[tokio::test]
async fn read_voice_of_shop() {
    let (chat, costs) =
        start_chat("{\"buyers\":\"People who bake.\",\"tone\":\"not shown\"}").await;
    let reader = VoiceReader::new(Arc::new(chat));
    let id = Uuid::new_v4();
    let voice = reader.read_voice(id, "We sell flour").await.unwrap();
    let task = list_costs(&costs)[0].task;
    assert_eq!((task.work, task.workspace_id), (AiWork::Brand, Some(id)));
    assert_eq!(
        (voice.buyers.as_str(), voice.tone.as_str()),
        ("People who bake", "")
    );
}
