use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMarketingRepository, SurrealStore, SurrealUsageRepository,
    SurrealVideoRepository,
};
use kilat_core::domain::marketing::{AdDraft, ProductDraft, TechniqueDraft};
use kilat_core::domain::marketing_port::{MarketingRepository, VideoRepository};
use kilat_core::domain::port::UsageRepository;
use kilat_core::domain::video::{Video, VideoStatus, VideoTicket};
use uuid::Uuid;

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    Some(
        SurrealStore::connect(&config)
            .await
            .expect("SurrealDB did not connect."),
    )
}

fn build_drafts() -> (ProductDraft, AdDraft, TechniqueDraft) {
    let product = serde_json::from_value(serde_json::json!({
        "source": "lazada", "source_url": "https://x/p", "title": "Mask",
        "price": 1000, "sold_count": null, "rating": null, "shop_name": null,
        "image_url": null, "description": null
    }))
    .expect("Product draft did not parse.");
    let ad = serde_json::from_value(serde_json::json!({
        "source": "meta_ads", "source_url": "https://x/a", "title": "Glow", "brand": null,
        "body": null, "landing_url": null, "video_url": null, "industry": null,
        "objective": null, "like_count": null, "click_rate": null
    }))
    .expect("Ad draft did not parse.");
    let technique = TechniqueDraft {
        hook: "h".into(),
        offer: "o".into(),
        call_to_action: "c".into(),
        format: "f".into(),
        emotion: "e".into(),
        summary: "s".into(),
    };
    (product, ad, technique)
}

async fn create_test_video(store: SurrealStore, tenant_id: Uuid) -> Video {
    let marketing = SurrealMarketingRepository::new(store.clone());
    let (product_draft, ad_draft, technique_draft) = build_drafts();
    let product = marketing
        .save_product(tenant_id, &product_draft)
        .await
        .expect("Could not save the product.");
    let ad = marketing
        .save_ad(tenant_id, &ad_draft)
        .await
        .expect("Could not save the ad.");
    let technique = marketing
        .create_technique(&ad, &technique_draft)
        .await
        .expect("Could not create the technique.");
    SurrealVideoRepository::new(store)
        .create(&product, &technique)
        .await
        .expect("Could not create the video.")
}

async fn claim_video(videos: &SurrealVideoRepository, ticket: &VideoTicket) -> Option<Video> {
    videos
        .claim(ticket)
        .await
        .expect("Could not claim the video.")
}

async fn load_pending(videos: &SurrealVideoRepository) -> Vec<Uuid> {
    videos
        .load_pending_ids()
        .await
        .expect("Could not load the pending videos.")
}

#[tokio::test]
async fn claim_takes_video_once() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let video = create_test_video(store.clone(), tenant_id).await;
    let videos = SurrealVideoRepository::new(store);
    let count = videos
        .count_last_day(tenant_id)
        .await
        .expect("Could not count the videos.");
    assert_eq!(count, 1);
    assert!(load_pending(&videos).await.contains(&video.id));
    let first = VideoTicket {
        video_id: video.id,
        is_redelivered: false,
    };
    let claimed = claim_video(&videos, &first)
        .await
        .expect("The pending video was not claimed.");
    assert_eq!(claimed.id, video.id);
    assert_eq!(claimed.status, VideoStatus::Running);
    assert!(claim_video(&videos, &first).await.is_none());
    assert!(!load_pending(&videos).await.contains(&video.id));
}

#[tokio::test]
async fn claim_resumes_redelivered_video() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let video = create_test_video(store.clone(), tenant_id).await;
    let videos = SurrealVideoRepository::new(store);
    let first = VideoTicket {
        video_id: video.id,
        is_redelivered: false,
    };
    let redelivered = VideoTicket {
        is_redelivered: true,
        ..first
    };
    assert!(claim_video(&videos, &first).await.is_some());
    assert!(claim_video(&videos, &redelivered).await.is_some());
    videos
        .set_completed(video.id, "a.mp4")
        .await
        .expect("Could not complete the video.");
    let done = videos
        .find(tenant_id, video.id)
        .await
        .expect("Could not find the video.")
        .expect("The completed video is missing.");
    assert_eq!(done.file_name.as_deref(), Some("a.mp4"));
    assert!(claim_video(&videos, &redelivered).await.is_none());
}

async fn load_usage_total(usage: &SurrealUsageRepository, tenant_id: Uuid) -> i64 {
    let since = chrono::Utc::now() - chrono::Duration::hours(1);
    usage
        .load_usage_total(tenant_id, since)
        .await
        .expect("Could not sum the usage.")
}

#[tokio::test]
async fn load_sums_usage() {
    let Some(store) = connect_store().await else {
        return;
    };
    let usage = SurrealUsageRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let since = chrono::Utc::now() - chrono::Duration::hours(1);
    assert_eq!(load_usage_total(&usage, tenant_id).await, 0);
    for bytes in [100, 50] {
        usage
            .record(tenant_id, Uuid::new_v4(), bytes)
            .await
            .expect("Could not record the usage.");
    }
    assert_eq!(load_usage_total(&usage, tenant_id).await, 150);
    let count = usage
        .count_for_tenant(tenant_id, since)
        .await
        .expect("Could not count the usage.");
    assert_eq!(count, 2);
    let rows = usage
        .list_for_tenant(tenant_id, 10, 0)
        .await
        .expect("Could not list the usage.");
    assert_eq!(rows.len(), 2);
}
