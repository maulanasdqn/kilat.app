use chrono::Utc;
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::second_step::{SecondStepRepository, StepStart};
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

fn build_start(secret: &str) -> StepStart {
    StepStart {
        secret: secret.to_string(),
        turn: 10,
        spare_codes: vec!["a".to_string(), "b".to_string()],
    }
}

#[tokio::test]
async fn start_secret_one_time() -> anyhow::Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let steps = SurrealAccountRepository::new(store);
    let id = Uuid::new_v4();
    assert_eq!(steps.find_second_step(id).await?, None);
    assert!(!steps.start_next_secret(id, &build_start("one")).await?);
    steps.save_next_secret(id, "one").await?;
    steps.save_next_secret(id, "two").await?;
    let waiting = steps.find_second_step(id).await?.unwrap_or_default();
    assert_eq!(waiting.find_fresh_secret(Utc::now()), Some("two"));
    assert_eq!((waiting.secret, waiting.started_at), (None, None));
    assert!(!steps.take_step_turn(id, 5).await?);
    assert!(!steps.start_next_secret(id, &build_start("one")).await?);
    assert!(steps.start_next_secret(id, &build_start("two")).await?);
    assert!(!steps.start_next_secret(id, &build_start("two")).await?);
    let step = steps.find_second_step(id).await?.unwrap_or_default();
    assert!(step.started_at.is_some() && step.next_secret_at.is_none());
    assert_eq!((step.secret.as_deref(), step.last_turn), (Some("two"), 10));
    steps.save_next_secret(id, "three").await?;
    let both = steps.find_second_step(id).await?.unwrap_or_default();
    assert_eq!(both.next_secret.as_deref(), Some("three"));
    assert_eq!(
        (both.secret, both.started_at),
        (step.secret, step.started_at)
    );
    assert!(steps.start_next_secret(id, &build_start("three")).await?);
    let moved = steps.find_second_step(id).await?.unwrap_or_default();
    assert_eq!(
        (moved.secret.as_deref(), moved.next_secret),
        (Some("three"), None)
    );
    assert_eq!(moved.started_at, step.started_at);
    Ok(())
}

#[tokio::test]
async fn take_code_one_time() -> anyhow::Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let steps = SurrealAccountRepository::new(store);
    let id = Uuid::new_v4();
    steps.save_next_secret(id, "one").await?;
    steps.start_next_secret(id, &build_start("one")).await?;
    assert!(!steps.take_step_turn(id, 10).await?);
    let (first, second) = tokio::join!(steps.take_step_turn(id, 11), steps.take_step_turn(id, 11));
    assert_ne!(first?, second?);
    let (first, second) = tokio::join!(
        steps.take_spare_code(id, "a"),
        steps.take_spare_code(id, "a")
    );
    assert_ne!(first?, second?);
    assert!(!steps.take_spare_code(id, "c").await?);
    assert!(steps.save_spare_codes(id, &["c".to_string()]).await?);
    assert!(!steps.take_spare_code(id, "b").await?);
    assert!(steps.take_spare_code(id, "c").await?);
    steps.delete_second_step(id).await?;
    assert_eq!(steps.find_second_step(id).await?, None);
    assert!(!steps.save_spare_codes(id, &["c".to_string()]).await?);
    Ok(())
}
