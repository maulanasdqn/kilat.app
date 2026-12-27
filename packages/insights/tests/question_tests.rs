#![allow(clippy::unwrap_used)]

use std::sync::{Arc, Mutex};

use axum::routing::post;
use axum::{Json, Router};
use kilat_core::adapter::memory::MemoryCustomerRepository;
use kilat_core::domain::buyer_question::{CommentedVideo, VideoComment};
use kilat_core::domain::question_port::{QuestionFinding, QuestionTask};
use kilat_insights::chat::{ChatApi, ChatConfig};
use kilat_insights::question_finder::QuestionFinder;
use serde_json::{json, Value};

const REPLY: &str = r#"{"questions":[{"text":"Which grind?","comments":[1,3],"videos":[2]},{"text":"Which cup?"}]}"#;

async fn start_finder(seen: Arc<Mutex<Value>>) -> QuestionFinder {
    let reply = move |Json(body): Json<Value>| async move {
        *seen.lock().unwrap() = body;
        Json(json!({ "choices": [{ "message": { "content": REPLY } }] }))
    };
    let app = Router::new().route("/chat/completions", post(reply));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    QuestionFinder::new(Arc::new(ChatApi::new(
        ChatConfig {
            base_url,
            api_key: "secret".into(),
            model: "test/model".into(),
        },
        Arc::new(MemoryCustomerRepository::default()),
    )))
}

fn build_video(title: &str, texts: &[&str]) -> CommentedVideo {
    let comments = texts.iter().map(|text| VideoComment {
        link: "https://example.com".to_string(),
        text: (*text).to_string(),
    });
    CommentedVideo {
        title: title.to_string(),
        about: "long ".repeat(200),
        comments: comments.collect(),
        ..CommentedVideo::default()
    }
}

#[tokio::test]
async fn send_numbered_comments() {
    let seen = Arc::new(Mutex::new(Value::Null));
    let finder = start_finder(seen.clone()).await;
    let videos = [
        build_video("One", &["Grind?", "Cup?"]),
        build_video("Two", &["Which grind size?"]),
    ];
    let task = QuestionTask {
        workspace_id: None,
        product: "coffee beans",
        question: Some("Is it fresh?"),
        videos: &videos,
        known: &["Which grind?".to_string()],
    };
    let found = finder.find_questions(task).await.unwrap();
    assert_eq!(
        (found[0].comments.as_slice(), found[0].videos.as_slice()),
        ([1, 3].as_slice(), [2].as_slice())
    );
    assert!(
        found[1].comments.is_empty(),
        "A missing list is an empty list."
    );
    let body = seen.lock().unwrap().clone();
    let content: Value =
        serde_json::from_str(body["messages"][1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        content["comments"][2],
        json!({ "number": 3, "text": "Which grind size?" })
    );
    assert_eq!(content["videos"][1]["number"], 2);
    assert_eq!(content["videos"][0]["text"].as_str().unwrap().len(), 300);
    assert_eq!(content["known"][0], "Which grind?");
    assert_eq!(
        (&content["product"], &content["question"]),
        (&json!("coffee beans"), &json!("Is it fresh?"))
    );
}
