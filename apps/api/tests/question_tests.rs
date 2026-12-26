#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod common;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::http::{Method, StatusCode};
use chrono::Utc;
use common::build_marketing_state;
use common::post_world::PostWorld;
use kilat_api::http::marketing::questions::looks::run_question_turn;
use kilat_api::http::marketing::questions::QuestionSetup;
use kilat_core::adapter::memory::MemoryQuestionRepository;
use kilat_core::application::question_service::QuestionService;
use kilat_core::domain::buyer_question::{
    CommentedVideo, QuestionDraft, QuestionTopic, VideoComment,
};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::Result;
use kilat_core::domain::question_port::{CommentReader, QuestionFinding, QuestionTask};
use serde_json::{json, Value};

#[derive(Default)]
struct FakeSource {
    is_broken: AtomicBool,
    is_silent: AtomicBool,
    reads: AtomicUsize,
}

#[async_trait]
impl CommentReader for FakeSource {
    async fn read_comments(&self, _: &QuestionTopic) -> Result<Vec<CommentedVideo>> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        if self.is_broken.load(Ordering::Relaxed) {
            return Err(DomainError::Upstream("no answer".into()));
        }
        let end = if self.is_silent.load(Ordering::Relaxed) {
            "!"
        } else {
            "?"
        };
        let build = |name: &str, followers: i64| CommentedVideo {
            link: format!("https://example.com/{name}"),
            title: name.to_string(),
            channel: format!("{name} channel"),
            followers: Some(followers),
            comments: ["a", "b"]
                .map(|id| VideoComment {
                    link: format!("https://example.com/{name}#{id}"),
                    text: format!("{id}{end}"),
                })
                .to_vec(),
            ..CommentedVideo::default()
        };
        Ok(vec![build("small", 10), build("large", 200_000)])
    }
}

#[async_trait]
impl QuestionFinding for FakeSource {
    async fn find_questions(&self, _: QuestionTask<'_>) -> Result<Vec<QuestionDraft>> {
        let build = |text: &str, comments: &[usize], videos: &[usize]| QuestionDraft {
            text: text.to_string(),
            comments: comments.to_vec(),
            videos: videos.to_vec(),
        };
        Ok(vec![
            build("How do I grind it?", &[1, 3, 4], &[2]),
            build("How long do beans stay fresh?", &[2], &[1]),
        ])
    }
}

async fn build_world(daily_looks: i64) -> (PostWorld, Arc<FakeSource>) {
    let source = Arc::new(FakeSource::default());
    let mut marketing = build_marketing_state();
    marketing.questions = QuestionSetup {
        service: Some(Arc::new(QuestionService {
            questions: Arc::new(MemoryQuestionRepository::default()),
            comments: source.clone(),
            finder: source.clone(),
        })),
        daily_looks,
    };
    let world = PostWorld::build_from(marketing).await;
    let brand = json!({
        "step": "done", "name": "Harbor", "offer": "Coffee", "product_types": ["Coffee beans"],
        "website": "glow.com"
    });
    let answer = world.send((Method::PUT, "/brand"), brand).await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
    let countries = json!({ "countries": ["US"] });
    let answer = world
        .send((Method::PUT, "/brand/countries"), countries)
        .await;
    assert!(answer.status.is_success(), "{}", answer.json);
    (world, source)
}

async fn load_questions(world: &PostWorld, search: &str) -> Value {
    let path = format!("/questions?search={search}");
    for _ in 0..200 {
        let answer = world.send((Method::GET, &path), Value::Null).await;
        assert_eq!(answer.status, StatusCode::OK, "{}", answer.json);
        if answer.json["is_looking"] == false {
            return answer.json;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("The look did not end.");
}

#[tokio::test]
async fn show_questions_of_brand() {
    let (world, source) = build_world(5).await;
    let page = load_questions(&world, "").await;
    let items = page["items"].as_array().unwrap();
    assert_eq!(items[0]["text"], "How long do beans stay fresh?");
    assert_eq!(
        (&items[0]["asks"], &items[0]["answer"]),
        (&json!(1), &Value::Null)
    );
    assert_eq!(items[1]["asks"], 3);
    assert_eq!(
        items[1]["places"][1]["comments"].as_array().unwrap().len(),
        2
    );
    assert_eq!(items[1]["answer"]["channel"], "large channel");
    assert_eq!(load_questions(&world, "GRIND").await["total"], 1);
    assert_eq!(source.reads.load(Ordering::Relaxed), 1);
    let answer = world.send((Method::GET, "/account"), Value::Null).await;
    assert_eq!(answer.json["questions"], "open");
}

#[tokio::test]
async fn write_post_for_question() {
    let (world, _) = build_world(5).await;
    let page = load_questions(&world, "").await;
    let id = &page["items"][0]["id"];
    let post = world.create_post(json!({ "question_id": id })).await;
    let request = world.writer.requests.lock().unwrap()[0].clone();
    assert_eq!(
        request.question.as_deref(),
        Some("How long do beans stay fresh?")
    );
    assert_eq!(request.theme, None);
    let page = load_questions(&world, "").await;
    assert_eq!(page["items"][0]["post"]["id"], post["id"]);
    assert_eq!(page["items"][1]["post"], Value::Null);
    let missing = json!({ "question_id": uuid::Uuid::new_v4() });
    let answer = world.send((Method::POST, "/posts"), missing).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn show_empty_list_reason() {
    let (world, source) = build_world(5).await;
    source.is_broken.store(true, Ordering::Relaxed);
    let page = load_questions(&world, "").await;
    assert_eq!(page["topics"][0]["state"], "failed");
    let (world, source) = build_world(5).await;
    source.is_silent.store(true, Ordering::Relaxed);
    let page = load_questions(&world, "").await;
    assert_eq!(page["topics"][0]["state"], "empty");
    let (world, source) = build_world(0).await;
    let page = load_questions(&world, "").await;
    assert_eq!(page["topics"][0]["state"], "waiting");
    assert_eq!(source.reads.load(Ordering::Relaxed), 0);
}

#[tokio::test]
async fn read_once_each_night() {
    let (world, source) = build_world(5).await;
    let state = &world.accounts.state;
    run_question_turn(state, Utc::now()).await.unwrap();
    run_question_turn(state, Utc::now()).await.unwrap();
    assert_eq!(source.reads.load(Ordering::Relaxed), 1);
    assert_eq!(load_questions(&world, "").await["total"], 2);
}

#[tokio::test]
async fn hide_questions_without_source() {
    let world = PostWorld::build().await;
    let answer = world.send((Method::GET, "/questions"), Value::Null).await;
    assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE);
    let answer = world.send((Method::GET, "/account"), Value::Null).await;
    assert_eq!(answer.json["questions"], "closed");
}
