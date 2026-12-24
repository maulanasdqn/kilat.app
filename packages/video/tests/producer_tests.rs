use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use kilat_core::adapter::memory::{
    MemoryMarketingRepository, MemoryMediaStore, MemoryVideoQueue, MemoryVideoRepository,
};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{AdDraft, Product, ProductDraft, Technique, TechniqueDraft};
use kilat_core::domain::marketing_port::{
    MarketingRepository, ScriptWriting, VideoQueue, VideoRendering, VideoRepository,
};
use kilat_core::domain::port::Result;
use kilat_core::domain::video::{RenderRequest, RenderState, Video, VideoScript, VideoStatus};
use kilat_video::producer::{ProducerPorts, VideoProducer};
use uuid::Uuid;

struct FakeWriter;

#[async_trait]
impl ScriptWriting for FakeWriter {
    async fn write_script(&self, _: &Product, technique: &Technique) -> Result<VideoScript> {
        Ok(VideoScript {
            scene: technique.details.hook.clone(),
            narration: "Halo".into(),
            caption: "Caption".into(),
        })
    }
}

struct FakeRenderer {
    submit_count: AtomicU32,
    check_count: AtomicU32,
    final_state: RenderState,
}

#[async_trait]
impl VideoRendering for FakeRenderer {
    async fn submit(&self, request: &RenderRequest) -> Result<String> {
        assert!(request.prompt.contains("Halo"));
        self.submit_count.fetch_add(1, Ordering::SeqCst);
        Ok("task-1".into())
    }

    async fn fetch_state(&self, _: &str) -> Result<RenderState> {
        match self.check_count.fetch_add(1, Ordering::SeqCst) {
            0 => Ok(RenderState::Running),
            1 => Err(DomainError::Upstream("short outage".into())),
            _ => Ok(self.final_state.clone()),
        }
    }

    async fn fetch_file(&self, _: &str) -> Result<Vec<u8>> {
        Ok(b"mp4".to_vec())
    }
}

struct Fixture {
    videos: Arc<MemoryVideoRepository>,
    queue: Arc<MemoryVideoQueue>,
    renderer: Arc<FakeRenderer>,
    producer: VideoProducer,
    video: Video,
}

async fn save_inputs(marketing: &MemoryMarketingRepository) -> (Product, Technique) {
    let tenant_id = Uuid::new_v4();
    let product: ProductDraft = serde_json::from_str(
        r#"{"source":"manual","source_url":"https://example.com/p","title":"Serum"}"#,
    )
    .unwrap();
    let ad: AdDraft = serde_json::from_str(
        r#"{"source":"manual","source_url":"https://example.com/a","title":"Promo"}"#,
    )
    .unwrap();
    let technique: TechniqueDraft = serde_json::from_str(
        r#"{"hook":"h","offer":"o","call_to_action":"c","format":"f","emotion":"e","summary":"s"}"#,
    )
    .unwrap();
    let product = marketing.save_product(tenant_id, &product).await.unwrap();
    let ad = marketing.save_ad(tenant_id, &ad).await.unwrap();
    let technique = marketing.create_technique(&ad, &technique).await.unwrap();
    (product, technique)
}

async fn build_fixture(final_state: RenderState) -> Fixture {
    let marketing = Arc::new(MemoryMarketingRepository::default());
    let videos = Arc::new(MemoryVideoRepository::default());
    let renderer = Arc::new(FakeRenderer {
        submit_count: AtomicU32::new(0),
        check_count: AtomicU32::new(0),
        final_state,
    });
    let (product, technique) = save_inputs(&marketing).await;
    let video = videos.create(&product, &technique).await.unwrap();
    let queue = Arc::new(MemoryVideoQueue::default());
    queue.enqueue_video(video.id).await.unwrap();
    let ports = ProducerPorts {
        videos: videos.clone(),
        queue: queue.clone(),
        marketing,
        writer: Arc::new(FakeWriter),
        renderer: renderer.clone(),
        media: Arc::new(MemoryMediaStore::default()),
    };
    Fixture {
        videos,
        queue,
        renderer,
        producer: VideoProducer::new(ports, Duration::from_millis(1)),
        video,
    }
}

impl Fixture {
    async fn produce(&self) -> Video {
        assert!(self.producer.produce_next().await.unwrap());
        let found = self.videos.find(self.video.tenant_id, self.video.id).await;
        found.unwrap().unwrap()
    }
}

fn build_success() -> RenderState {
    RenderState::Succeeded {
        video_url: "https://example.com/v.mp4".into(),
    }
}

#[tokio::test]
async fn completes_video_after_short_outage() {
    let fixture = build_fixture(build_success()).await;
    let video = fixture.produce().await;
    assert_eq!(video.status, VideoStatus::Completed);
    assert_eq!(video.narration.as_deref(), Some("Halo"));
    assert_eq!(fixture.queue.count_unacked(), 0);
    assert!(!fixture.producer.produce_next().await.unwrap());
}

#[tokio::test]
async fn resumes_render_without_second_payment() {
    let fixture = build_fixture(build_success()).await;
    let saved = fixture
        .videos
        .save_render_task(fixture.video.id, "task-0")
        .await;
    saved.unwrap();
    let video = fixture.produce().await;
    assert_eq!(video.status, VideoStatus::Completed);
    assert_eq!(fixture.renderer.submit_count.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn records_reason_of_failed_render() {
    let reason = "blocked image".to_string();
    let fixture = build_fixture(RenderState::Failed { reason }).await;
    let video = fixture.produce().await;
    assert_eq!(video.status, VideoStatus::Failed);
    assert!(video.error.unwrap().contains("blocked image"));
}

#[tokio::test]
async fn skips_duplicate_message_of_running_video() {
    let fixture = build_fixture(build_success()).await;
    fixture.queue.enqueue_video(fixture.video.id).await.unwrap();
    let ticket = fixture.queue.dequeue_video(Duration::ZERO).await.unwrap();
    let claimed = fixture.videos.claim(&ticket.unwrap()).await.unwrap();
    assert!(claimed.is_some());
    assert!(fixture.producer.produce_next().await.unwrap());
    assert_eq!(fixture.renderer.submit_count.load(Ordering::SeqCst), 0);
    let found = fixture
        .videos
        .find(fixture.video.tenant_id, fixture.video.id)
        .await;
    assert_eq!(found.unwrap().unwrap().status, VideoStatus::Running);
}

#[tokio::test]
async fn resumes_running_video_after_redelivery() {
    let fixture = build_fixture(build_success()).await;
    let ticket = fixture.queue.dequeue_video(Duration::ZERO).await.unwrap();
    fixture.videos.claim(&ticket.unwrap()).await.unwrap();
    fixture.queue.push_redelivered(fixture.video.id);
    let video = fixture.produce().await;
    assert_eq!(video.status, VideoStatus::Completed);
    assert_eq!(fixture.queue.count_unacked(), 0);
}

#[tokio::test]
async fn requeues_pending_videos_at_start() {
    let fixture = build_fixture(build_success()).await;
    assert_eq!(fixture.producer.requeue_pending().await.unwrap(), 1);
    assert_eq!(fixture.queue.count_waiting(), 2);
    fixture.produce().await;
    assert!(fixture.producer.produce_next().await.unwrap());
    assert_eq!(fixture.renderer.submit_count.load(Ordering::SeqCst), 1);
    assert!(!fixture.producer.produce_next().await.unwrap());
}
