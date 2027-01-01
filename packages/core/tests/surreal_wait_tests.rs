use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealSearchRepository, SurrealStore};
use kilat_core::domain::port::Result;
use kilat_core::domain::search_port::SearchRepository;
use kilat_core::domain::search_wait::SearchWait;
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
    let store = SurrealStore::connect(&config).await;
    Some(store.expect("SurrealDB did not connect."))
}

#[tokio::test]
async fn take_wait_once() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let searches = SurrealSearchRepository::new(store);
    let wait = SearchWait {
        catalog_id: Uuid::new_v4(),
        workspace_id: Uuid::new_v4(),
        person_id: Uuid::new_v4(),
        word: "coffee grinder".into(),
        country: "US,GB".into(),
        asked_at: Utc::now(),
    };
    searches.save_wait(&wait).await?;
    let later = SearchWait {
        asked_at: wait.asked_at + Duration::hours(1),
        ..wait.clone()
    };
    searches.save_wait(&later).await?;
    let found = searches.list_waits().await?;
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].asked_at - wait.asked_at).num_seconds(), 0);
    assert_eq!(found[0].person_id, wait.person_id);
    let visit = wait.build_visit();
    assert!(!searches.try_take_wait(Uuid::new_v4(), &visit).await?);
    assert!(searches.try_take_wait(wait.workspace_id, &visit).await?);
    assert!(!searches.try_take_wait(wait.workspace_id, &visit).await?);
    assert!(searches.list_waits().await?.is_empty());
    Ok(())
}
