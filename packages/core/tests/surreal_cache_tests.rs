use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealInflightLock, SurrealResponseCache, SurrealStore,
};
use kilat_core::domain::entity::ScrapeJobResult;
use kilat_core::domain::port::{InflightLock, ResponseCache};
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

fn build_result() -> ScrapeJobResult {
    ScrapeJobResult {
        final_url: "https://shop.test/".into(),
        http_status: 200,
        html_length: 13,
        html: Some("<html></html>".into()),
        extracted: serde_json::json!({ "title": "Shop" }),
        screenshot_base64: None,
        blocked: false,
        proxy_used: None,
        profile_used: "auto".into(),
        elapsed_ms: 10,
        attempts: 1,
    }
}

#[tokio::test]
async fn save_expire_flush_cache() {
    let Some(store) = connect_store().await else {
        return;
    };
    let cache = SurrealResponseCache::new(store, 300);
    let url = "https://shop.test/a";
    assert!(cache.get(url).await.expect("The get failed.").is_none());
    cache
        .set(url, &build_result(), None)
        .await
        .expect("The set failed.");
    assert!(cache.get(url).await.expect("The get failed.").is_some());
    cache
        .set("https://shop.test/old", &build_result(), Some(0))
        .await
        .expect("The set failed.");
    let stats = cache.stats().await.expect("The stats failed.");
    assert_eq!(stats.keys, 1);
    assert!(
        stats.size_bytes > 0,
        "The cache size must count the saved result."
    );
    assert_eq!(
        cache.delete_expired().await.expect("The cleanup failed."),
        1
    );
    assert_eq!(cache.flush().await.expect("The flush failed."), 1);
    assert!(cache.get(url).await.expect("The get failed.").is_none());
}

#[tokio::test]
async fn acquire_allows_one_holder() {
    let Some(store) = connect_store().await else {
        return;
    };
    let lock = SurrealInflightLock::new(store);
    let key = "https://shop.test/b";
    let (first, second) = (Uuid::new_v4(), Uuid::new_v4());
    let take = |job_id| lock.try_acquire(key, job_id);
    assert!(take(first).await.expect("The acquire failed."));
    assert!(!take(second).await.expect("The acquire failed."));
    assert!(take(first).await.expect("The acquire failed."));
    lock.release(key, second)
        .await
        .expect("The release failed.");
    assert!(lock.is_held(key).await.expect("The check failed."));
    lock.release(key, first).await.expect("The release failed.");
    assert!(!lock.is_held(key).await.expect("The check failed."));
    assert!(take(second).await.expect("The acquire failed."));
}
