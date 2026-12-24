use kilat_core::adapter::surreal::{SurrealConfig, SurrealStore};
use uuid::Uuid;

#[tokio::test]
async fn start_programs_together() {
    let Ok(url) = std::env::var("KILAT_TEST_SURREAL_URL") else {
        return;
    };
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let started = tokio::join!(
        SurrealStore::connect(&config),
        SurrealStore::connect(&config),
        SurrealStore::connect(&config),
    );
    assert!(started.0.is_ok() && started.1.is_ok() && started.2.is_ok());
}
