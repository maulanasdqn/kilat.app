use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::http::{Method, StatusCode};
use kilat_api::http::marketing::questions::QuestionSetup;
use kilat_core::adapter::memory::{MemoryOwnQuestionRepository, MemoryQuestionRepository};
use kilat_core::application::question_service::QuestionService;
use kilat_core::domain::brand_profile::BrandDetails;
use kilat_core::domain::buyer_question::{
    CommentedVideo, QuestionDraft, QuestionTopic, VideoComment,
};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::Result;
use kilat_core::domain::question_port::{CommentReader, QuestionFinding, QuestionTask};
use serde_json::{json, Value};

use super::build_marketing_state;
use super::post_world::PostWorld;

#[derive(Default)]
pub struct FakeSource {
    pub is_broken: AtomicBool,
    pub is_silent: AtomicBool,
    pub reads: AtomicUsize,
    pub tasks: Mutex<Vec<(String, Option<String>)>>,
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

    async fn list_open_comments(&self, links: &[String]) -> Result<Vec<String>> {
        Ok(links.to_vec())
    }
}

#[async_trait]
impl QuestionFinding for FakeSource {
    async fn find_questions(&self, task: QuestionTask<'_>) -> Result<Vec<QuestionDraft>> {
        let row = (task.product.to_string(), task.question.map(str::to_string));
        self.tasks.lock().unwrap().push(row);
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

pub fn build_setup(daily_looks: i64) -> (QuestionSetup, Arc<FakeSource>) {
    let source = Arc::new(FakeSource::default());
    let setup = QuestionSetup {
        service: Some(Arc::new(QuestionService {
            questions: Arc::new(MemoryQuestionRepository::default()),
            comments: source.clone(),
            finder: source.clone(),
            own: Arc::new(MemoryOwnQuestionRepository::default()),
        })),
        daily_looks,
    };
    (setup, source)
}

async fn build_empty_world(daily_looks: i64) -> (PostWorld, Arc<FakeSource>) {
    let (setup, source) = build_setup(daily_looks);
    let mut marketing = build_marketing_state();
    marketing.questions = setup;
    (PostWorld::build_from(marketing).await, source)
}

pub async fn build_world(daily_looks: i64) -> (PostWorld, Arc<FakeSource>) {
    let (world, source) = build_empty_world(daily_looks).await;
    save_brand(&world).await;
    (world, source)
}

pub async fn build_quiet_world(daily_looks: i64) -> (PostWorld, Arc<FakeSource>) {
    let (world, source) = build_empty_world(daily_looks).await;
    let (_, token) = world.cookie.split_once('=').unwrap();
    let service = &world.accounts.state.accounts.service;
    let signed_in = service.find_session(token).await.unwrap().unwrap();
    let workspace_id = signed_in.tenant.id;
    let brands = &world.accounts.state.marketing.brands;
    let details = BrandDetails {
        name: "Harbor".into(),
        offer: "Coffee".into(),
        product_types: vec!["Coffee beans".into()],
        ..BrandDetails::default()
    };
    let codes = ["US".to_string()];
    brands.save_details(workspace_id, &details).await.unwrap();
    brands.save_countries(workspace_id, &codes).await.unwrap();
    brands.save_visit(workspace_id).await.unwrap();
    (world, source)
}

pub async fn save_brand(world: &PostWorld) {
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
}

pub async fn load_questions(world: &PostWorld, search: &str) -> Value {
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
