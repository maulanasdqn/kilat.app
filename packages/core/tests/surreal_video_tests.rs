use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMarketingRepository, SurrealStore, SurrealUsageRepository,
    SurrealVideoRepository,
};
use kilat_core::domain::marketing::{AdDraft, ProductDraft, TechniqueDraft};
use kilat_core::domain::marketing_port::{MarketingRepository, VideoRepository};
use kilat_core::domain::port::UsageRepository;
use kilat_core::domain::video::{VideoStatus, VideoTicket};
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

#[tokio::test]
async fn claims_and_completes_videos() {
    let Some(store) = connect_store().await else {
        return;
    };
    let marketing = SurrealMarketingRepository::new(store.clone());
    let videos = SurrealVideoRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let (product_draft, ad_draft, technique_draft) = build_drafts();
    let product = marketing
        .save_product(tenant_id, &product_draft)
        .await
        .expect("Product failed.");
    let ad = marketing
        .save_ad(tenant_id, &ad_draft)
        .await
        .expect("Ad failed.");
    let technique = marketing
        .create_technique(&ad, &technique_draft)
        .await
        .expect("Technique failed.");
    let video = videos
        .create(&product, &technique)
        .await
        .expect("Video failed.");
    assert_eq!(
        videos
            .count_last_day(tenant_id)
            .await
            .expect("Count failed."),
        1
    );
    let pending = videos.load_pending_ids().await.expect("Load failed.");
    assert!(pending.contains(&video.id));
    let first = VideoTicket {
        video_id: video.id,
        is_redelivered: false,
    };
    let claimed = videos
        .claim(&first)
        .await
        .expect("Claim failed.")
        .expect("No video.");
    assert_eq!(claimed.id, video.id);
    assert_eq!(claimed.status, VideoStatus::Running);
    assert!(videos.claim(&first).await.expect("Claim failed.").is_none());
    let redelivered = VideoTicket {
        is_redelivered: true,
        ..first
    };
    assert!(videos
        .claim(&redelivered)
        .await
        .expect("Claim failed.")
        .is_some());
    let pending = videos.load_pending_ids().await.expect("Load failed.");
    assert!(!pending.contains(&video.id));
    videos
        .set_completed(video.id, "a.mp4")
        .await
        .expect("Complete failed.");
    let done = videos
        .find(tenant_id, video.id)
        .await
        .expect("Find failed.")
        .expect("No video.");
    assert_eq!(done.file_name.as_deref(), Some("a.mp4"));
    assert!(videos
        .claim(&redelivered)
        .await
        .expect("Claim failed.")
        .is_none());
}

#[tokio::test]
async fn sums_usage() {
    let Some(store) = connect_store().await else {
        return;
    };
    let usage = SurrealUsageRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let since = chrono::Utc::now() - chrono::Duration::hours(1);
    assert_eq!(
        usage
            .total_for_tenant(tenant_id, since)
            .await
            .expect("Sum failed."),
        0
    );
    usage
        .record(tenant_id, Uuid::new_v4(), 100)
        .await
        .expect("Record failed.");
    usage
        .record(tenant_id, Uuid::new_v4(), 50)
        .await
        .expect("Record failed.");
    assert_eq!(
        usage
            .total_for_tenant(tenant_id, since)
            .await
            .expect("Sum failed."),
        150
    );
    assert_eq!(
        usage
            .count_for_tenant(tenant_id, since)
            .await
            .expect("Count failed."),
        2
    );
    assert_eq!(
        usage
            .list_for_tenant(tenant_id, 10, 0)
            .await
            .expect("List failed.")
            .len(),
        2
    );
}
