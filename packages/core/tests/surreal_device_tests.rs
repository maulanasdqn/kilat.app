use chrono::{Duration, SubsecRound, Utc};
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::account::SessionDraft;
use kilat_core::domain::account_port::AccountRepository;
use kilat_core::domain::device::DeviceRepository;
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
async fn list_and_delete_devices() -> anyhow::Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let accounts = SurrealAccountRepository::new(store);
    let (person_id, other_id) = (Uuid::new_v4(), Uuid::new_v4());
    for (person_id, name, days) in [
        (person_id, "one", 3),
        (person_id, "two", 9),
        (person_id, "three", 6),
        (person_id, "old", -1),
        (other_id, "strange", 3),
    ] {
        let draft = SessionDraft {
            person_id,
            token_hash: name.to_string(),
            expires_at: (Utc::now() + Duration::days(days)).trunc_subsecs(3),
        };
        accounts.save_session(&draft).await?;
        if name != "two" {
            accounts.save_device(name, name).await?;
        }
    }
    let rows = accounts.list_devices("one").await?;
    let names: Vec<_> = rows.iter().map(|row| row.name.as_deref()).collect();
    assert_eq!(names, [Some("one"), Some("three"), None]);
    assert!(rows[0].is_this && !rows[1].is_this);
    let strange = accounts.list_devices("strange").await?;
    accounts.delete_device("one", strange[0].id).await?;
    accounts.delete_device("one", rows[0].id).await?;
    assert_eq!(accounts.list_devices("one").await?.len(), 3);
    accounts.delete_device("one", rows[2].id).await?;
    assert_eq!(accounts.list_devices("one").await?.len(), 2);
    assert_eq!(accounts.list_devices("missing").await?, []);
    accounts.delete_other_devices("missing").await?;
    accounts.delete_other_devices("one").await?;
    assert_eq!(accounts.list_devices("one").await?.len(), 1);
    assert_eq!(accounts.list_devices("strange").await?.len(), 1);
    Ok(())
}
